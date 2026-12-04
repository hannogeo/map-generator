use map_generator_lib::smallcam;

fn main() {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    for path in paths {
        let bytes = std::fs::read(&path).expect("read image");
        let image = image::load_from_memory(&bytes).expect("decode").to_rgb8();
        match smallcam::score(&image) {
            Some(probability) => println!("{}\t{:.6}", path, probability),
            None => println!("{}\tERROR", path),
        }
    }
}