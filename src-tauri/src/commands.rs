use crate::engine;
use crate::models::{GoalUpdate, Goals, PanoDotTile, PlaceResult, PolygonInput, Settings};
use crate::providers::{google, Providers};
use futures::stream::{FuturesUnordered, StreamExt};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::sync::atomic::AtomicBool;
use tauri::{AppHandle, State};

pub struct RunState {
    pub stop: Arc<AtomicBool>,
    pub task: tokio::task::JoinHandle<()>,
    /// Live goals for the current run, editable while generating.
    pub goals: Goals,
}

#[derive(Default)]
pub struct GenerationState {
    pub runs: HashMap<String, RunState>,
}

#[tauri::command]
pub async fn start_generation(
    app: AppHandle,
    state: State<'_, Mutex<GenerationState>>,
    tab_id: String,
    settings: Settings,
    polygons: Vec<PolygonInput>,
) -> Result<(), String> {
    // Stop any running generation for this tab first.
    {
        let mut st = state.lock().unwrap();
        if let Some(run) = st.runs.remove(&tab_id) {
            run.stop.store(true, std::sync::atomic::Ordering::Relaxed);
            run.task.abort();
        }
    }

    let providers = Arc::new(Providers::new());
    if !settings.api_keys.mapycz.is_empty() {
        *providers.mapycz_key.lock().unwrap() = settings.api_keys.mapycz.clone();
    }

    let goals: Goals = Arc::new(Mutex::new(
        polygons
            .iter()
            .map(|p| (p.id.clone(), engine::polygon_needed(p)))
            .collect(),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let goals_clone = goals.clone();
    let stop_clone = stop.clone();
    let app_clone = app.clone();
    let settings_clone = settings.clone();
    let polygons_clone = polygons.clone();
    let providers_clone = providers.clone();
    let tab_id_clone = tab_id.clone();
    let task = tokio::spawn(async move {
        engine::run(
            app_clone,
            tab_id_clone,
            settings_clone,
            polygons_clone,
            providers_clone,
            stop_clone,
            goals_clone,
        )
        .await;
    });

    {
        let mut st = state.lock().unwrap();
        st.runs.insert(tab_id, RunState { stop, task, goals });
    }

    Ok(())
}

/// Fetch all panorama points in the requested z17 photometa tiles. The
/// frontend keeps its own tile cache, so this is only called for tiles that
/// enter the viewport at close zoom.
#[tauri::command]
pub async fn fetch_pano_dots(tiles: Vec<(u32, u32)>) -> Result<Vec<PanoDotTile>, String> {
    const MAX_TILES: usize = 256;
    if tiles.len() > MAX_TILES {
        return Err(format!("too many photometa tiles: {}", tiles.len()));
    }
    let providers = Providers::new();
    let mut requested = HashSet::new();
    let mut fetches = FuturesUnordered::new();
    for (x, y) in tiles {
        if !requested.insert((x, y)) {
            continue;
        }
        let providers = &providers;
        fetches.push(async move {
            let dots = google::fetch_pano_dots(providers, x, y).await;
            PanoDotTile { x, y, dots }
        });
    }
    let mut result = Vec::new();
    while let Some(tile) = fetches.next().await {
        result.push(tile);
    }
    Ok(result)
}

#[tauri::command]
pub fn stop_generation(state: State<'_, Mutex<GenerationState>>, tab_id: Option<String>) -> Result<(), String> {
    let mut st = state.lock().unwrap();
    if let Some(tab_id) = tab_id {
        if let Some(run) = st.runs.remove(&tab_id) {
            run.stop.store(true, std::sync::atomic::Ordering::Relaxed);
            run.task.abort();
        }
    } else {
        let runs = std::mem::take(&mut st.runs);
        for (_, run) in runs {
            run.stop.store(true, std::sync::atomic::Ordering::Relaxed);
            run.task.abort();
        }
    }
    Ok(())
}

/// Update goals for the active run without restarting it.
#[tauri::command]
pub fn update_goals(state: State<'_, Mutex<GenerationState>>, tab_id: String, goals: Vec<GoalUpdate>) -> Result<(), String> {
    let st = state.lock().unwrap();
    if let Some(run) = st.runs.get(&tab_id) {
        let mut live = run.goals.lock().unwrap();
        for update in goals {
            if let Some(slot) = live.get_mut(&update.id) {
                *slot = if update.nb_needed == 0 { 1 } else { update.nb_needed as usize };
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn search_places(query: String) -> Result<Vec<PlaceResult>, String> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }
    let url = format!(
        "https://nominatim.openstreetmap.org/search?q={}&format=json&addressdetails=1&limit=12",
        urlencoding(&query)
    );
    let client = reqwest::Client::builder()
        .user_agent("Map Generator/0.1")
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let value: Value = response.json().await.map_err(|e| e.to_string())?;
    let mut results = Vec::new();
    if let Some(array) = value.as_array() {
        for item in array {
            results.push(PlaceResult {
                display_name: item
                    .get("display_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                osm_id: item.get("osm_id").and_then(|v| v.as_i64()).unwrap_or(0),
                osm_type: item.get("osm_type").and_then(|v| v.as_str()).map(|s| s.to_string()),
                addresstype: item
                    .get("addresstype")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                address: item.get("address").cloned(),
                lat: item.get("lat").and_then(|v| v.as_str()).map(|s| s.to_string()),
                lon: item.get("lon").and_then(|v| v.as_str()).map(|s| s.to_string()),
            });
        }
    }
    Ok(results)
}

#[tauri::command]
pub async fn fetch_text(url: String) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("Map Generator/0.1")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    response.text().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn write_text_file(path: String, content: String) -> Result<(), String> {
    if let Some(parent) = Path::new(&path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&path, content).map_err(|e| e.to_string())
}

fn urlencoding(value: &str) -> String {
    // Minimal percent-encoding for query values.
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => {
                out.push('%');
                out.push_str(&format!("{:02X}", byte));
            }
        }
    }
    out
}