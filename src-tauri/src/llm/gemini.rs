use super::LlmError;
use serde_json::json;

pub struct GeminiClient {
    api_key: String,
    client: reqwest::Client,
    model: String,
}

impl GeminiClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: reqwest::Client::new(),
            model: "gemini-1.5-pro".to_string(), // Updated model name for 2026/latest
        }
    }

    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }

    pub async fn complete(&self, prompt: &str) -> Result<String, LlmError> {
        let request_body = json!({
            "contents": [{
                "parts": [{
                    "text": prompt
                }]
            }],
            "generationConfig": {
                "temperature": 0.3,
                "maxOutputTokens": 4096,
            }
        });

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let response = self.client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }

        let result: serde_json::Value = response.json().await?;
        
        let content = result["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| LlmError::ApiError("Invalid response format".to_string()))?;

        Ok(content.to_string())
    }

    pub async fn complete_with_images(
        &self,
        prompt: &str,
        images_base64: Vec<String>,
    ) -> Result<String, LlmError> {
        let mut parts = Vec::new();

        // Text prompt
        parts.push(json!({
            "text": prompt
        }));

        // Images
        for img in images_base64.iter().take(10) {
            parts.push(json!({
                "inline_data": {
                    "mime_type": "image/jpeg",
                    "data": img
                }
            }));
        }

        let request_body = json!({
            "contents": [{
                "parts": parts
            }],
            "generationConfig": {
                "temperature": 0.3,
                "maxOutputTokens": 4096,
            }
        });

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let response = self.client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }

        let result: serde_json::Value = response.json().await?;
        
        let content = result["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| LlmError::ApiError("Invalid response format".to_string()))?;

        Ok(content.to_string())
    }

    pub async fn test_connection(&self) -> Result<bool, LlmError> {
        let request_body = json!({
            "contents": [{
                "parts": [{
                    "text": "Hello"
                }]
            }],
            "generationConfig": {
                "maxOutputTokens": 5,
            }
        });

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            "gemini-1.5-flash", self.api_key
        );

        let response = self.client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        Ok(response.status().is_success())
    }
}
