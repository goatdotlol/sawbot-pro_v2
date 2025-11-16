use tauri::Window;
use crate::commands::DrawingConfig;
use super::mouse_control::MouseController;

pub async fn draw(window: &Window, image_data: &str, config: &DrawingConfig) {
    println!("Matrix dot drawing started");
    
    // Decode image
    let data = if image_data.starts_with("data:") {
        image_data.split(',').nth(1).unwrap_or(image_data)
    } else {
        image_data
    };
    
    let decoded = match base64::decode(data) {
        Ok(d) => d,
        Err(e) => {
            println!("Failed to decode image: {}", e);
            return;
        }
    };
    
    let img = match image::load_from_memory(&decoded) {
        Ok(i) => i.to_luma8(),
        Err(e) => {
            println!("Failed to load image: {}", e);
            return;
        }
    };
    
    let (img_width, img_height) = img.dimensions();
    println!("Image dimensions: {}x{}", img_width, img_height);
    
    // Initialize mouse controller
    let mut mouse = MouseController::new();
    
    // Calculate cell size based on canvas size
    let cell_size = 4; // pixels per cell
    let cols = (config.canvas_width / cell_size) as usize;
    let rows = (config.canvas_height / cell_size) as usize;
    
    println!("Drawing grid: {}x{} cells", cols, rows);
    
    // Emit start event
    let _ = window.emit("drawing-progress", serde_json::json!({
        "progress": 0,
        "status": "starting"
    }));
    
    // Delay before starting
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
    
    // Matrix dot algorithm
    let mut dots_placed = 0;
    let total_dots = cols * rows;
    
    for row in 0..rows {
        for col in 0..cols {
            // Calculate position in original image
            let img_x = ((col as f32 / cols as f32) * img_width as f32) as u32;
            let img_y = ((row as f32 / rows as f32) * img_height as f32) as u32;
            
            // Get pixel brightness
            let pixel = img.get_pixel(
                img_x.min(img_width - 1),
                img_y.min(img_height - 1)
            );
            let brightness = pixel[0];
            
            // Draw dot if dark enough (inverted for drawing on white canvas)
            if brightness < 128 {
                let screen_x = config.canvas_x + (col as u32 * cell_size);
                let screen_y = config.canvas_y + (row as u32 * cell_size);
                
                mouse.click_at(screen_x as i32, screen_y as i32);
                
                // Delay based on speed (higher speed = less delay)
                let delay_ms = 50 / config.speed.max(1);
                tokio::time::sleep(tokio::time::Duration::from_millis(delay_ms as u64)).await;
            }
            
            dots_placed += 1;
            
            // Emit progress every 100 dots
            if dots_placed % 100 == 0 {
                let progress = (dots_placed as f32 / total_dots as f32 * 100.0) as u32;
                let _ = window.emit("drawing-progress", serde_json::json!({
                    "progress": progress,
                    "status": "drawing",
                    "dots_placed": dots_placed,
                    "total_dots": total_dots
                }));
            }
        }
    }
    
    // Emit completion
    let _ = window.emit("drawing-progress", serde_json::json!({
        "progress": 100,
        "status": "completed",
        "dots_placed": dots_placed
    }));
    
    println!("Drawing completed! Placed {} dots", dots_placed);
}