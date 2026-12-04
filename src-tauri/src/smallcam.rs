//! Smallcam (DustBuster / DBV1) detector for Google Gen 4 panoramas.
//!
//! Smallcam and the standard Gen 4 camera share every metadata field, so the
//! only reliable signal is the imagery. Looking straight down at the camera
//! unit separates them cleanly: a Smallcam panorama hides the vehicle under a
//! large, featurless blurred dome, while a Gen 4 car (or a road without any
//! blur) keeps its texture and edges.
//!
//! The detector therefore downloads four nadir crops per panorama, tiles them
//! into one 2x2 mosaic covering the whole lower hemisphere, and runs a small
//! CNN over it. Results are cached per panorama id.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use futures::future::join_all;
use image::imageops::FilterType;
use tract_onnx::prelude::*;

/// Must match `scripts/smallcam/train.py`.
const YAWS: [u32; 4] = [0, 90, 180, 270];
const PITCH: u32 = 90;
const FOV: u32 = 110;
const TILE: u32 = 256;
const INPUT: usize = 320;
const THRESHOLD: f32 = 0.5;

const MODEL: &[u8] = include_bytes!("../models/smallcam.onnx");

const THUMBNAIL_URL: &str = "https://streetviewpixels-pa.googleapis.com/v1/thumbnail";

fn cache() -> &'static Mutex<HashMap<String, Option<bool>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<bool>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .build()
            .unwrap_or_default()
    })
}

type Plan = std::sync::Arc<tract_onnx::tract_core::model::typed::TypedRunnableModel>;

fn model() -> Option<&'static Plan> {
    static MODEL_PLAN: OnceLock<Option<Plan>> = OnceLock::new();
    MODEL_PLAN
        .get_or_init(|| {
            let mut reader = std::io::Cursor::new(MODEL);
            let mut model = tract_onnx::onnx().model_for_read(&mut reader).ok()?;
            model
                .set_input_fact(
                    0,
                    f32::fact([1, 3, INPUT, INPUT]).into(),
                )
                .ok()?;
            model.into_typed().ok()?.into_optimized().ok()?.into_runnable().ok()
        })
        .as_ref()
}

/// Loads and optimises the model ahead of the first classification, so the
/// first Smallcam candidate does not stall a whole batch of generators.
pub fn preload() {
    let _ = model();
}

/// Synchronous cache lookup used by the generation filters.
/// `None` means "not classified yet, or the thumbnails were unavailable".
pub fn cached(pano_id: &str) -> Option<bool> {
    cache().lock().ok()?.get(pano_id).copied().flatten()
}

/// Classifies a panorama on demand and returns the cached answer.
/// `None` means the thumbnails could not be fetched, so callers should fall
/// back to another signal instead of guessing.
pub async fn detect(pano_id: &str) -> Option<bool> {
    if let Some(value) = cached(pano_id) {
        return Some(value);
    }
    warm(pano_id).await
}

/// Classifies a panorama and stores the result. Cheap to call repeatedly and
/// safe to call concurrently: a panorama already in flight is skipped.
pub async fn warm(pano_id: &str) -> Option<bool> {
    if let Some(value) = cached(pano_id) {
        return Some(value);
    }

    let result = classify(pano_id).await;

    if let Ok(mut map) = cache().lock() {
        // Long sessions can walk a whole country; keep the cache bounded.
        if map.len() > 50_000 {
            map.clear();
        }
        map.insert(pano_id.to_string(), result);
    }
    result
}

async fn classify(pano_id: &str) -> Option<bool> {
    let Some(mosaic) = fetch_mosaic(pano_id).await else {
        if std::env::var_os("SMALLCAM_DEBUG").is_some() {
            eprintln!("smallcam {pano_id}: thumbnails unavailable");
        }
        return None;
    };
    let result = score(&mosaic).map(|probability| probability >= THRESHOLD);
    if std::env::var_os("SMALLCAM_DEBUG").is_some() {
        eprintln!("smallcam {pano_id}: {result:?}");
    }
    result
}

/// Probability that an assembled 512x512 nadir mosaic shows a Smallcam unit.
/// Exposed so the trained model can be checked against its Python reference.
pub fn score(mosaic: &image::RgbImage) -> Option<f32> {
    let plan = model()?;
    let input = tensor_from_mosaic(mosaic)?;
    let outputs = plan.run(tvec!(input.into())).ok()?;
    let value = *outputs.first()?.view().as_slice::<f32>().ok()?.first()?;
    Some(1.0 / (1.0 + (-value).exp()))
}

async fn fetch_mosaic(pano_id: &str) -> Option<image::RgbImage> {
    let requests = YAWS.iter().map(|yaw| {
        let url = format!(
            "{THUMBNAIL_URL}?cb_client=maps_sv.tactile&panoid={pano_id}&w={TILE}&h={TILE}\
             &yaw={yaw}&pitch={PITCH}&thumbfov={FOV}"
        );
        async move {
            let response = client().get(url).send().await.ok()?;
            let bytes = response.bytes().await.ok()?;
            // Google answers with a 585-byte black placeholder for panoramas it
            // will not serve; a black "smooth" tile would read as Smallcam.
            if bytes.len() < 2_000 {
                return None;
            }
            image::load_from_memory(&bytes).ok().map(|image| {
                image.resize_exact(TILE, TILE, FilterType::Triangle).to_rgb8()
            })
        }
    });

    let tiles = join_all(requests).await;
    let mut mosaic = image::RgbImage::new(TILE * 2, TILE * 2);
    for (index, tile) in tiles.into_iter().enumerate() {
        let tile = tile?;
        let x = (index as u32 % 2) * TILE;
        let y = (index as u32 / 2) * TILE;
        image::imageops::replace(&mut mosaic, &tile, x as i64, y as i64);
    }
    // A uniformly black mosaic is a failed fetch, not a dark panorama.
    let mean = mosaic.pixels().map(|p| p.0.iter().map(|v| *v as f32).sum::<f32>()).sum::<f32>()
        / (mosaic.pixels().len() as f32 * 3.0);
    if mean < 8.0 {
        return None;
    }
    Some(mosaic)
}

fn tensor_from_mosaic(mosaic: &image::RgbImage) -> Option<Tensor> {
    let resized =
        image::imageops::resize(mosaic, INPUT as u32, INPUT as u32, FilterType::Triangle);
    let mut data = vec![0f32; 3 * INPUT * INPUT];
    let plane = INPUT * INPUT;
    for (index, pixel) in resized.pixels().enumerate() {
        for channel in 0..3 {
            data[channel * plane + index] = (pixel[channel] as f32 / 255.0 - 0.45) / 0.25;
        }
    }
    tract_ndarray::Array4::from_shape_vec((1, 3, INPUT, INPUT), data)
        .ok()
        .map(|array| array.into_tensor().into())
}