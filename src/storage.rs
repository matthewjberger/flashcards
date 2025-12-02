use crate::models::AppData;
use web_sys::window;

const STORAGE_KEY: &str = "flashcards_app_data";

pub fn save_app_data(data: &AppData) -> Result<(), String> {
    let window = window().ok_or("No window object")?;
    let storage = window
        .local_storage()
        .map_err(|_| "Failed to access localStorage")?
        .ok_or("localStorage not available")?;

    let json = serde_json::to_string(data).map_err(|error| error.to_string())?;

    storage
        .set_item(STORAGE_KEY, &json)
        .map_err(|_| "Failed to save to localStorage")?;

    Ok(())
}

pub fn load_app_data() -> AppData {
    let result: Result<AppData, String> = (|| {
        let window = window().ok_or("No window object")?;
        let storage = window
            .local_storage()
            .map_err(|_| "Failed to access localStorage")?
            .ok_or("localStorage not available")?;

        let json = storage
            .get_item(STORAGE_KEY)
            .map_err(|_| "Failed to read from localStorage")?
            .ok_or("No data found")?;

        serde_json::from_str(&json).map_err(|error| error.to_string())
    })();

    result.unwrap_or_default()
}

pub fn export_app_data(data: &AppData) -> Result<String, String> {
    serde_json::to_string_pretty(data).map_err(|error| error.to_string())
}

pub fn import_app_data(json: &str) -> Result<AppData, String> {
    serde_json::from_str(json).map_err(|error| error.to_string())
}

pub fn clear_app_data() -> Result<(), String> {
    let window = window().ok_or("No window object")?;
    let storage = window
        .local_storage()
        .map_err(|_| "Failed to access localStorage")?
        .ok_or("localStorage not available")?;

    storage
        .remove_item(STORAGE_KEY)
        .map_err(|_| "Failed to clear localStorage")?;

    Ok(())
}
