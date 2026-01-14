use reqwest::Client;
use std::time::Duration;
use serde::de::DeserializeOwned;
use anyhow::Result;

/// HTTP客户端封装
pub struct HttpClient {
    client: Client,
    base_url: String,
}

impl HttpClient {
    pub fn new(base_url: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        
        Self { client, base_url }
    }
    
    /// GET请求
    pub async fn get<T>(&self, path: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let url = format!("{}{}", self.base_url, path);
        let response = self.client
            .get(&url)
            .send()
            .await?
            .error_for_status()?;
        
        Ok(response.json().await?)
    }
    
    /// POST请求
    pub async fn post<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: serde::Serialize,
    {
        let url = format!("{}{}", self.base_url, path);
        let response = self.client
            .post(&url)
            .json(body)
            .send()
            .await?
            .error_for_status()?;
        
        Ok(response.json().await?)
    }
    
    /// 带重试的GET请求（指数退避）
    pub async fn get_with_retry<T>(&self, path: &str, max_retries: u32) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let mut last_error = None;
        for attempt in 0..=max_retries {
            match self.get(path).await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < max_retries {
                        tokio::time::sleep(Duration::from_millis(100 * 2_u64.pow(attempt))).await;
                    }
                }
            }
        }
        Err(last_error.unwrap())
    }
}
