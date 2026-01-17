use super::{LlmError, SummaryResult, KeyPoint, Section};
use serde_json::json;

pub struct OpenAIClient {
    api_key: String,
    client: reqwest::Client,
    model: String,
}

impl OpenAIClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: reqwest::Client::new(),
            model: "gpt-4o".to_string(),
        }
    }

    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }

    pub async fn complete(&self, prompt: &str) -> Result<String, LlmError> {
        let request_body = json!({
            "model": self.model,
            "messages": [
                {
                    "role": "system",
                    "content": "You are an expert at analyzing video content and creating comprehensive, well-organized summaries."
                },
                {
                    "role": "user",
                    "content": prompt
                }
            ],
            "temperature": 0.3,
            "max_tokens": 4096
        });

        let response = self.client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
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
        
        let content = result["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| LlmError::ApiError("Invalid response format".to_string()))?;

        Ok(content.to_string())
    }

    pub async fn complete_with_images(
        &self,
        prompt: &str,
        images_base64: Vec<String>,
    ) -> Result<String, LlmError> {
        let mut content = vec![json!({
            "type": "text",
            "text": prompt
        })];

        for img in images_base64.iter().take(10) { // Limit to 10 images
            content.push(json!({
                "type": "image_url",
                "image_url": {
                    "url": format!("data:image/jpeg;base64,{}", img),
                    "detail": "low"
                }
            }));
        }

        let request_body = json!({
            "model": "gpt-4o",
            "messages": [
                {
                    "role": "system",
                    "content": "You are an expert at analyzing video content and creating comprehensive, well-organized summaries."
                },
                {
                    "role": "user",
                    "content": content
                }
            ],
            "temperature": 0.3,
            "max_tokens": 4096
        });

        let response = self.client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }

        let result: serde_json::Value = response.json().await?;
        
        let content = result["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| LlmError::ApiError("Invalid response format".to_string()))?;

        Ok(content.to_string())
    }

    pub async fn test_connection(&self) -> Result<bool, LlmError> {
        let request_body = json!({
            "model": "gpt-4o-mini",
            "messages": [
                {"role": "user", "content": "Hello"}
            ],
            "max_tokens": 5
        });

        let response = self.client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        Ok(response.status().is_success())
    }
}
