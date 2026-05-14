use reqwest::multipart;
use serde_json::Value;





// Tauri command to fetch store movements from the external DigiERP API
// This runs only once when the app loads (called from React useEffect with empty dependency array)
#[tauri::command]
async fn store_movements() -> Result<Value, String> {
    let client = reqwest::Client::new();

    // Build the multipart form with query parameters for the API
    let form = multipart::Form::new()
        .text("tp", "userStoreItemMovtOnDate")  // Transaction type
        .text("cp", "0_")                       // Company prefix
        .text("id", "427")                      // User ID
        .text("date", "2026-05-04")             // Start date
        .text("edate", "2026-05-04")            // End date
        .text("loc_code", "FR001")              // Location code
        .text("stock_id", "0001");              // Stock ID

    // Send POST request to the DigiERP API
    let response = client
        .post("https://nyala.digerp.com/process.php")
        .multipart(form)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    // Parse the response as JSON
    let json: Value = response
        .json()
        .await
        .map_err(|e| e.to_string())?;

    // Log the raw API response for debugging
    eprintln!("API Response: {}", serde_json::to_string_pretty(&json).unwrap_or_default());

    // Extract the data array from the response
    // The API might return data in different structures, so we check several possibilities
    let data = if json.is_array() {
        // If response is already an array, use it directly
        json
    } else if let Some(data_array) = json.get("data") {
        // Check if there's a "data" field containing the array
        if data_array.is_array() {
            data_array.clone()
        } else {
            serde_json::json!([data_array])
        }
    } else if let Some(records) = json.get("records") {
        // Check if there's a "records" field
        if records.is_array() {
            records.clone()
        } else {
            serde_json::json!([records])
        }
    } else if let Some(result) = json.get("result") {
        // Check if there's a "result" field
        if result.is_array() {
            result.clone()
        } else {
            serde_json::json!([result])
        }
    } else if json.is_object() {
        // If it's an object, try to find any array values within it
        let mut found_array = None;
        for (_, value) in json.as_object().unwrap().iter() {
            if value.is_array() {
                found_array = Some(value.clone());
                break;
            }
        }
        found_array.unwrap_or_else(|| serde_json::json!([json]))
    } else {
        // Fallback: wrap the response in an array
        serde_json::json!([json])
    };

    // Log the extracted data for debugging
    eprintln!("Extracted data: {}", serde_json::to_string_pretty(&data).unwrap_or_default());
    Ok(data)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![store_movements])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
