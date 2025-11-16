use serde::{Deserialize, Serialize};
use tauri::Window;
use crate::drawing;

#[derive(Debug, Serialize, Deserialize)]
pub struct ImageData {
    pub data: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DrawingConfig {
    pub method: String,
    pub speed: u32,
    pub canvas_x: u32,
    pub canvas_y: u32,
    pub canvas_width: u32,
    pub canvas_height: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CanvasRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ColorPalette {
    pub colors: Vec<String>,
}

// Process uploaded image
#[tauri::command]
pub async fn process_image(image_data: String) -> Result<ImageData, String> {
    println!("Processing image...");
    
    // Remove data URL prefix if present
    let data = if image_data.starts_with("data:") {
        image_data.split(',').nth(1).unwrap_or(&image_data)
    } else {
        &image_data
    };
    
    // Decode base64
    let decoded = base64::decode(data).map_err(|e| format!("Failed to decode: {}", e))?;
    
    // Load image
    let img = image::load_from_memory(&decoded)
        .map_err(|e| format!("Failed to load image: {}", e))?;
    
    println!("Image processed: {}x{}", img.width(), img.height());
    
    Ok(ImageData {
        data: image_data,
        width: img.width(),
        height: img.height(),
    })
}

// Start drawing automation
#[tauri::command]
pub async fn start_drawing(
    window: Window,
    image_data: String,
    config: DrawingConfig,
) -> Result<String, String> {
    println!("Starting drawing with method: {}", config.method);
    
    // Spawn drawing task
    tokio::spawn(async move {
        match config.method.as_str() {
            "matrix-dot" => {
                drawing::matrix_dot::draw(&window, &image_data, &config).await;
            }
            "floyd-steinberg" => {
                drawing::algorithms::floyd_steinberg(&window, &image_data, &config).await;
            }
            "continuous-line" => {
                drawing::algorithms::continuous_line(&window, &image_data, &config).await;
            }
            "spiral" => {
                drawing::algorithms::spiral_raster(&window, &image_data, &config).await;
            }
            _ => {
                println!("Unknown drawing method: {}", config.method);
            }
        }
    });
    
    Ok("Drawing started".to_string())
}

// Stop drawing
#[tauri::command]
pub async fn stop_drawing() -> Result<String, String> {
    println!("Stopping drawing");
    // TODO: Implement stop mechanism with atomic flag
    Ok("Drawing stopped".to_string())
}

// Pause drawing
#[tauri::command]
pub async fn pause_drawing() -> Result<String, String> {
    println!("Pausing drawing");
    // TODO: Implement pause mechanism
    Ok("Drawing paused".to_string())
}

// Capture screenshot for canvas detection
#[tauri::command]
pub async fn capture_screenshot() -> Result<String, String> {
    println!("Capturing screenshot...");
    
    let screens = screenshots::Screen::all()
        .map_err(|e| format!("Failed to get screens: {}", e))?;
    
    if let Some(screen) = screens.first() {
        let image = screen
            .capture()
            .map_err(|e| format!("Failed to capture: {}", e))?;
        
        // Convert to base64
        let mut buffer = Vec::new();
        let mut encoder = image::codecs::png::PngEncoder::new(&mut buffer);
        encoder
            .encode(
                &image.rgba(),
                image.width(),
                image.height(),
                image::ColorType::Rgba8,
            )
            .map_err(|e| format!("Failed to encode: {}", e))?;
        
        let base64_data = base64::encode(&buffer);
        Ok(format!("data:image/png;base64,{}", base64_data))
    } else {
        Err("No screens found".to_string())
    }
}

// Set window always on top
#[tauri::command]
pub async fn set_always_on_top(window: Window, on_top: bool) -> Result<(), String> {
    window.set_always_on_top(on_top).map_err(|e| e.to_string())
}

// Auto-detect canvas region
#[tauri::command]
pub async fn detect_canvas() -> Result<CanvasRegion, String> {
    println!("Detecting canvas region...");
    
    // TODO: Implement actual canvas detection
    // For now, return a default region
    Ok(CanvasRegion {
        x: 100,
        y: 100,
        width: 800,
        height: 600,
    })
}

// Get color palette from image
#[tauri::command]
pub async fn get_color_palette(image_data: String) -> Result<ColorPalette, String> {
    println!("Extracting color palette...");
    
    // TODO: Implement color extraction
    // For now, return common colors
    Ok(ColorPalette {
        colors: vec![
            "#000000".to_string(),
            "#FFFFFF".to_string(),
            "#FF0000".to_string(),
            "#00FF00".to_string(),
            "#0000FF".to_string(),
        ],
    })
}