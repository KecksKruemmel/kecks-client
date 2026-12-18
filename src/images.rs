use crate::net;
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::RgbaImage;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

pub struct Images {
    map: HashMap<String, Option<TextureHandle>>,
    jobs: Sender<(String, u32)>,
    done: Receiver<(String, Option<ColorImage>)>,
}

fn color_image(img: &RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img)
}

fn decode(source: &str, max: u32) -> Option<ColorImage> {
    let bytes = if source.starts_with("https://") { net::get_bytes(source).ok()? } else { std::fs::read(source).ok()? };
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    reader.limits(limits);
    let img = reader.decode().ok()?;
    let img = if img.width() > max || img.height() > max { img.thumbnail(max, max) } else { img };
    Some(color_image(&img.to_rgba8()))
}

impl Images {
    pub fn new(ctx: &egui::Context) -> Self {
        let (jobs, todo) = channel::<(String, u32)>();
        let (send, done) = channel();
        let todo = Arc::new(Mutex::new(todo));
        for _ in 0..4 {
            let (todo, send, ctx) = (todo.clone(), send.clone(), ctx.clone());
            std::thread::spawn(move || {
                loop {
                    let job = todo.lock().unwrap().recv();
                    let Ok((source, max)) = job else { break };
                    let result = decode(&source, max);
                    let _ = send.send((source, result));
                    ctx.request_repaint();
                }
            });
        }
        Images { map: HashMap::new(), jobs, done }
    }

    pub fn get(&mut self, ctx: &egui::Context, source: &str, max: u32) -> Option<TextureHandle> {
        while let Ok((key, image)) = self.done.try_recv() {
            let tex = image.map(|i| ctx.load_texture(&key, i, TextureOptions::LINEAR));
            self.map.insert(key, tex);
        }
        match self.map.get(source) {
            Some(tex) => tex.clone(),
            None => {
                self.map.insert(source.into(), None);
                let _ = self.jobs.send((source.into(), max));
                None
            }
        }
    }
}
