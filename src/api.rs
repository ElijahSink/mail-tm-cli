use reqwest::blocking::Client;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const BASE: &str = "https://api.mail.tm";

pub struct Api {
    client: Client,
    token: Option<String>,
}

#[derive(Deserialize)]
pub struct Domain {
    pub domain: String,
}

#[derive(Deserialize)]
struct DomainCollection {
    #[serde(rename = "hydra:member")]
    pub members: Vec<Domain>,
}

#[derive(Serialize)]
struct Credentials {
    address: String,
    password: String,
}

#[derive(Deserialize)]
pub struct TokenResponse {
    pub token: String,
    pub id: String,
}

impl Api {
    pub fn new(token: Option<String>) -> Self {
        Self {
            client: Client::new(),
            token,
        }
    }

    fn auth_header(&self) -> String {
        format!("Bearer {}", self.token.as_deref().unwrap_or(""))
    }

    pub fn get_domains(&self) -> Result<Vec<Domain>, String> {
        let resp = self
            .client
            .get(format!("{BASE}/domains"))
            .send()
            .map_err(|e| e.to_string())?;
        let col: DomainCollection = resp.json().map_err(|e| e.to_string())?;
        Ok(col.members)
    }

    pub fn create_account(&self, address: &str, password: &str) -> Result<Value, String> {
        let resp = self
            .client
            .post(format!("{BASE}/accounts"))
            .header(CONTENT_TYPE, "application/json")
            .json(&Credentials {
                address: address.to_string(),
                password: password.to_string(),
            })
            .send()
            .map_err(|e| e.to_string())?;
        resp.json().map_err(|e| e.to_string())
    }

    pub fn get_token(&self, address: &str, password: &str) -> Result<TokenResponse, String> {
        let resp = self
            .client
            .post(format!("{BASE}/token"))
            .header(CONTENT_TYPE, "application/json")
            .json(&Credentials {
                address: address.to_string(),
                password: password.to_string(),
            })
            .send()
            .map_err(|e| e.to_string())?;
        resp.json().map_err(|e| e.to_string())
    }

    pub fn get_account(&self) -> Result<Value, String> {
        let resp = self
            .client
            .get(format!("{BASE}/me"))
            .header(AUTHORIZATION, self.auth_header())
            .send()
            .map_err(|e| e.to_string())?;
        if resp.status().is_success() {
            resp.json().map_err(|e| e.to_string())
        } else {
            Err(format!("status {}", resp.status()))
        }
    }

    pub fn delete_account(&self, account_id: &str) -> Result<(), String> {
        let resp = self
            .client
            .delete(format!("{BASE}/accounts/{account_id}"))
            .header(AUTHORIZATION, self.auth_header())
            .send()
            .map_err(|e| e.to_string())?;
        if resp.status().is_success() || resp.status().as_u16() == 204 {
            Ok(())
        } else {
            Err(format!("status {}", resp.status()))
        }
    }

    pub fn list_messages(&self) -> Result<Vec<Value>, String> {
        let resp = self
            .client
            .get(format!("{BASE}/messages"))
            .header(AUTHORIZATION, self.auth_header())
            .send()
            .map_err(|e| e.to_string())?;
        let body: Value = resp.json().map_err(|e| e.to_string())?;
        let members = body
            .get("hydra:member")
            .and_then(|m| m.as_array())
            .cloned()
            .unwrap_or_default();
        Ok(members)
    }

    pub fn get_message(&self, id: &str) -> Result<Value, String> {
        let resp = self
            .client
            .get(format!("{BASE}/messages/{id}"))
            .header(AUTHORIZATION, self.auth_header())
            .send()
            .map_err(|e| e.to_string())?;
        resp.json().map_err(|e| e.to_string())
    }
}
