use super::LlmError;
use serde_json::json;

pub struct ClaudeClient {
    api_key: String,
    client: reqwest::Client,
    model: String,
}

impl ClaudeClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: reqwest::Client::new(),
            model: "claude-sonnet-4-20250514".to_string(),
        }
    }

    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }

    pub async fn complete(&self, prompt: &str) -> Result<String, LlmError> {
        let request_body = json!({
            "model": self.model,
            "max_tokens": 4096,
            "messages": [
                {
                    "role": "user",
                    "content": prompt
                }
            ],
            "system": "You are an expert at analyzing video content and creating comprehensive, well-organized summaries."
        });

        let response = self.client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if response.status() == 401 {
            return Err(LlmError::InvalidApiKey);
        }

        if response.status() == 429 {
            return Err(LlmError::RateLimited("Rate limited. Please try again later.".to_string()));
        }

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }

        let result: serde_json::Value = response.json().await?;
        
        let content = result["content"][0]["text"]
            .as_str()
            .ok_or_else(|| LlmError::ApiError("Invalid response format".to_string()))?;

        Ok(content.to_string())
    }

    pub async fn complete_with_images(
        &self,
        prompt: &str,
        images_base64: Vec<String>,
    ) -> Result<String, LlmError> {
        let mut content = vec![];

        for img in images_base64.iter().take(10) {
            content.push(json!({
                "type": "image",
                "source": {
                    "type": "base64",
                    "media_type": "image/jpeg",
                    "data": img
                }
            }));
        }

        content.push(json!({
            "type": "text",
            "text": prompt
        }));

        let request_body = json!({
            "model": self.model,
            "max_tokens": 4096,
            "messages": [
                {
                    "role": "user",
                    "content": content
                }
            ],
            "system": "You are an expert at analyzing video content and creating comprehensive, well-organized summaries."
        });

        let response = self.client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }

        let result: serde_json::Value = response.json().await?;
        
        let content = result["content"][0]["text"]
            .as_str()
            .ok_or_else(|| LlmError::ApiError("Invalid response format".to_string()))?;

        Ok(content.to_string())
    }

    pub async fn test_connection(&self) -> Result<bool, LlmError> {
        let request_body = json!({
            "model": "claude-sonnet-4-20250514",
            "max_tokens": 10,
            "messages": [
                {"role": "user", "content": "Hello"}
            ]
        });

        let response = self.client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        Ok(response.status().is_success())
    }
}
