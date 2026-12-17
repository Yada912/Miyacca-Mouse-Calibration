use eframe::egui;
use tray_icon::Icon;

const LOGO_PNG: &[u8] = include_bytes!("../../../assets/miyacca-logo.png");
const BADGE_PNG: &[u8] = include_bytes!("../../../assets/miyacca-icon-badge.png");

fn decode_rgba(bytes: &[u8]) -> (Vec<u8>, u32, u32) {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().expect("valid embedded PNG");
    let buf_len = reader.output_buffer_size().unwrap_or(0);
    let mut buf = vec![0; buf_len];
    let info = reader.next_frame(&mut buf).expect("valid PNG frame");
    buf.truncate(info.buffer_size());
    (buf, info.width, info.height)
}

pub fn window_icon() -> egui::IconData {
    let (rgba, width, height) = decode_rgba(BADGE_PNG);
    egui::IconData {
        rgba,
        width,
        height,
    }
}

pub fn tray_icon() -> Result<Icon, Box<dyn std::error::Error>> {
    let (rgba, width, height) = decode_rgba(BADGE_PNG);
    Ok(Icon::from_rgba(rgba, width, height)?)
}

pub fn load_logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let (rgba, width, height) = decode_rgba(LOGO_PNG);
    let img = egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);
    ctx.load_texture("miyacca_logo", img, egui::TextureOptions::LINEAR)
}
