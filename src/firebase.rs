use gloo_net::http::Request;
use serde_json::Value;
use crate::models::Gift;

const PROJECT_ID: &str = "apartament-natalia-castro";

pub async fn get_gifts() -> Vec<Gift> {
    let url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/gifts",
        PROJECT_ID
    );
    let response = match Request::get(&url).send().await {
        Ok(r) => r,
        Err(_) => return vec![],
    };
    let json: Value = match response.json().await {
        Ok(j) => j,
        Err(_) => return vec![],
    };
    let mut gifts = vec![];
    if let Some(documents) = json["documents"].as_array() {
        for doc in documents {
            let fields = &doc["fields"];
            let gift_id = doc["name"]
                .as_str()
                .unwrap_or("")
                .split('/')
                .last()
                .unwrap_or("")
                .to_string();
            let name = fields["name "]["stringValue"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let color = fields["color "]["stringValue"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let taken = fields["taken"]["booleanValue"]
                .as_bool()
                .unwrap_or(false);
            if !name.is_empty() {
                gifts.push(Gift { id: gift_id, name, color, taken });
            }
        }
    }
    gifts
}

pub async fn take_gift(gift_id: &str) {
    let url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/gifts/{}?updateMask.fieldPaths=taken",
        PROJECT_ID, gift_id
    );
    let body = serde_json::json!({
        "fields": {
            "taken": { "booleanValue": true }
        }
    });
    let _ = Request::patch(&url)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .unwrap()
        .send()
        .await;
}

pub async fn save_custom_gift(name: &str) {
    let url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/custom_gifts",
        PROJECT_ID
    );
    let body = serde_json::json!({
        "fields": {
            "gift": { "stringValue": name }
        }
    });
    let _ = Request::post(&url)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .unwrap()
        .send()
        .await;
}

pub async fn get_custom_gifts() -> Vec<String> {
    let url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/custom_gifts",
        PROJECT_ID
    );
    let response = match Request::get(&url).send().await {
        Ok(r) => r,
        Err(_) => return vec![],
    };
    let json: Value = match response.json().await {
        Ok(j) => j,
        Err(_) => return vec![],
    };
    let mut gifts = vec![];
    if let Some(documents) = json["documents"].as_array() {
        for doc in documents {
            let name = doc["fields"]["gift"]["stringValue"]
                .as_str()
                .unwrap_or("")
                .to_string();
            if !name.is_empty() {
                gifts.push(name);
            }
        }
    }
    gifts
}
