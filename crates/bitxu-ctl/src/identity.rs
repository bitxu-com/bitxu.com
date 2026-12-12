use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::env;
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BitxuUser {
    pub id: String,
    pub username: String,
    pub email: String,
    pub display_name: String,
    pub role: String,
    #[serde(default)]
    pub modules: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub email: String,
    pub display_name: String,
    #[serde(default = "default_role")]
    pub role: String,
    #[serde(default)]
    pub modules: Vec<String>,
    #[serde(default)]
    pub password: Option<String>,
}

fn default_role() -> String {
    "member".into()
}

#[derive(Debug, Error)]
pub enum IdentityError {
    #[error("Dades d'usuari invàlides: {0}")]
    InvalidInput(String),
    #[error("Conflicte d'usuari: {0}")]
    Conflict(String),
    #[error("Usuari '{0}' no trobat")]
    NotFound(String),
    #[error("Error del backend d'identitat: {0}")]
    Backend(String),
}

#[async_trait]
pub trait IdentityDirectory: Send + Sync {
    fn backend_name(&self) -> &'static str;
    async fn list_users(&self) -> Result<Vec<BitxuUser>, IdentityError>;
    async fn create_user(&self, req: CreateUserRequest) -> Result<BitxuUser, IdentityError>;
    async fn delete_user(&self, id: &str) -> Result<(), IdentityError>;
    async fn set_user_password(
        &self,
        username: &str,
        password: &str,
    ) -> Result<(), IdentityError>;
    async fn verify_credentials(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Option<BitxuUser>, IdentityError>;
}

pub struct SimulatedDirectory {
    users: Arc<RwLock<BTreeMap<String, BitxuUser>>>,
    passwords: Arc<RwLock<BTreeMap<String, String>>>,
}

impl Default for SimulatedDirectory {
    fn default() -> Self {
        let mut initial = BTreeMap::new();
        initial.insert(
            "admin".into(),
            BitxuUser {
                id: "admin".into(),
                username: "admin".into(),
                email: "admin@bitxu.home".into(),
                display_name: "Administrador Bitxu".into(),
                role: "admin".into(),
                modules: vec!["*".into()],
                created_at: Utc::now(),
            },
        );
        let mut passwords = BTreeMap::new();
        passwords.insert("admin".into(), "bitxu-dev-admin".into());
        Self {
            users: Arc::new(RwLock::new(initial)),
            passwords: Arc::new(RwLock::new(passwords)),
        }
    }
}

#[async_trait]
impl IdentityDirectory for SimulatedDirectory {
    fn backend_name(&self) -> &'static str {
        "simulated"
    }

    async fn list_users(&self) -> Result<Vec<BitxuUser>, IdentityError> {
        let guard = self.users.read().await;
        Ok(guard.values().cloned().collect())
    }

    async fn create_user(&self, req: CreateUserRequest) -> Result<BitxuUser, IdentityError> {
        let username = req.username.trim().to_lowercase();
        let email = req.email.trim().to_lowercase();
        let display_name = req.display_name.trim().to_string();
        if username.is_empty()
            || !username
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            return Err(IdentityError::InvalidInput(
                "username ha de ser un identificador vàlid en minúscules".into(),
            ));
        }
        if !email.contains('@') {
            return Err(IdentityError::InvalidInput(
                "cal indicar un correu electrònic vàlid".into(),
            ));
        }
        if display_name.is_empty() {
            return Err(IdentityError::InvalidInput(
                "display_name no pot ser buit".into(),
            ));
        }
        if req.role != "admin" && req.role != "member" {
            return Err(IdentityError::InvalidInput(
                "role ha de ser 'admin' o 'member'".into(),
            ));
        }

        let mut guard = self.users.write().await;
        if guard.contains_key(&username) {
            return Err(IdentityError::Conflict(format!(
                "Ja existeix un usuari amb username '{username}'"
            )));
        }
        if guard.values().any(|u| u.email == email) {
            return Err(IdentityError::Conflict(format!(
                "Ja existeix un usuari amb correu '{email}'"
            )));
        }

        let user = BitxuUser {
            id: username.clone(),
            username,
            email,
            display_name,
            role: req.role,
            modules: if req.modules.is_empty() {
                vec!["*".into()]
            } else {
                req.modules
            },
            created_at: Utc::now(),
        };
        guard.insert(user.id.clone(), user.clone());
        if let Some(pwd) = req.password.filter(|s| !s.is_empty()) {
            self.passwords
                .write()
                .await
                .insert(user.username.clone(), pwd);
        }
        Ok(user)
    }

    async fn delete_user(&self, id: &str) -> Result<(), IdentityError> {
        if id == "admin" {
            return Err(IdentityError::Conflict(
                "No es pot eliminar el compte administrador principal".into(),
            ));
        }
        let mut guard = self.users.write().await;
        if guard.remove(id).is_none() {
            return Err(IdentityError::NotFound(id.into()));
        }
        self.passwords.write().await.remove(id);
        Ok(())
    }

    async fn set_user_password(
        &self,
        username: &str,
        password: &str,
    ) -> Result<(), IdentityError> {
        let key = username.trim().to_lowercase();
        if !self.users.read().await.contains_key(&key) {
            return Err(IdentityError::NotFound(key));
        }
        self.passwords.write().await.insert(key, password.into());
        Ok(())
    }

    async fn verify_credentials(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Option<BitxuUser>, IdentityError> {
        let key = username.trim().to_lowercase();
        let stored_pwd = self.passwords.read().await.get(&key).cloned();
        if stored_pwd.as_deref() == Some(password) {
            Ok(self.users.read().await.get(&key).cloned())
        } else {
            Ok(None)
        }
    }
}

#[derive(Clone)]
pub struct LldapDirectory {
    base_url: String,
    admin_username: String,
    admin_password: String,
    client: reqwest::Client,
}

impl LldapDirectory {
    pub fn new(
        base_url: impl Into<String>,
        admin_username: impl Into<String>,
        admin_password: impl Into<String>,
    ) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            admin_username: admin_username.into(),
            admin_password: admin_password.into(),
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
        }
    }

    async fn login(&self) -> Result<String, IdentityError> {
        let resp = self
            .client
            .post(format!("{}/auth/simple/login", self.base_url))
            .json(&json!({
                "username": self.admin_username,
                "password": self.admin_password,
            }))
            .send()
            .await
            .map_err(|e| IdentityError::Backend(format!("Error connectant amb LLDAP: {e}")))?;

        if !resp.status().is_success() {
            return Err(IdentityError::Backend(format!(
                "LLDAP login ha retornat estat {}",
                resp.status()
            )));
        }
        let val: Value = resp
            .json()
            .await
            .map_err(|e| IdentityError::Backend(format!("Resposta login LLDAP invàlida: {e}")))?;
        val.get("token")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| IdentityError::Backend("LLDAP login no ha retornat 'token'".into()))
    }

    async fn graphql(&self, query: &str, variables: Value) -> Result<Value, IdentityError> {
        let token = self.login().await?;
        let resp = self
            .client
            .post(format!("{}/api/graphql", self.base_url))
            .bearer_auth(token)
            .json(&json!({ "query": query, "variables": variables }))
            .send()
            .await
            .map_err(|e| IdentityError::Backend(format!("Error GraphQL LLDAP: {e}")))?;

        if !resp.status().is_success() {
            return Err(IdentityError::Backend(format!(
                "LLDAP GraphQL ha retornat estat {}",
                resp.status()
            )));
        }
        let body: Value = resp
            .json()
            .await
            .map_err(|e| IdentityError::Backend(format!("JSON GraphQL LLDAP invàlid: {e}")))?;
        if let Some(errs) = body.get("errors").and_then(Value::as_array) {
            if !errs.is_empty() {
                return Err(IdentityError::Backend(format!(
                    "Errors GraphQL LLDAP: {}",
                    serde_json::to_string(errs).unwrap_or_default()
                )));
            }
        }
        body.get("data")
            .cloned()
            .ok_or_else(|| IdentityError::Backend("Resposta GraphQL sense camp 'data'".into()))
    }
}

#[async_trait]
impl IdentityDirectory for LldapDirectory {
    fn backend_name(&self) -> &'static str {
        "lldap"
    }

    async fn list_users(&self) -> Result<Vec<BitxuUser>, IdentityError> {
        let q = "query { users { id email displayName groups { displayName } } }";
        let data = self.graphql(q, json!({})).await?;
        let arr = data
            .get("users")
            .and_then(Value::as_array)
            .ok_or_else(|| IdentityError::Backend("Resposta LLDAP sense 'users'".into()))?;

        let now = Utc::now();
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            let id = item.get("id").and_then(Value::as_str).unwrap_or("").to_string();
            let email = item
                .get("email")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let display_name = item
                .get("displayName")
                .and_then(Value::as_str)
                .unwrap_or(&id)
                .to_string();
            let is_admin = item
                .get("groups")
                .and_then(Value::as_array)
                .map(|gs| {
                    gs.iter().any(|g| {
                        g.get("displayName")
                            .and_then(Value::as_str)
                            .map(|s| s.eq_ignore_ascii_case("lldap_admin"))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false);
            out.push(BitxuUser {
                username: id.clone(),
                id,
                email,
                display_name,
                role: if is_admin { "admin".into() } else { "member".into() },
                modules: vec!["*".into()],
                created_at: now,
            });
        }
        Ok(out)
    }

    async fn create_user(&self, req: CreateUserRequest) -> Result<BitxuUser, IdentityError> {
        let q = "mutation CreateUser($user: CreateUserInput!) { createUser(user: $user) { id email displayName } }";
        let vars = json!({
            "user": {
                "id": req.username.trim().to_lowercase(),
                "email": req.email.trim().to_lowercase(),
                "displayName": req.display_name.trim(),
            }
        });
        let data = self.graphql(q, vars).await?;
        let created = data
            .get("createUser")
            .ok_or_else(|| IdentityError::Backend("LLDAP sense camp 'createUser'".into()))?;
        let id = created
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or(&req.username)
            .to_string();
        let email = created
            .get("email")
            .and_then(Value::as_str)
            .unwrap_or(&req.email)
            .to_string();
        let display_name = created
            .get("displayName")
            .and_then(Value::as_str)
            .unwrap_or(&req.display_name)
            .to_string();

        Ok(BitxuUser {
            username: id.clone(),
            id,
            email,
            display_name,
            role: req.role,
            modules: if req.modules.is_empty() {
                vec!["*".into()]
            } else {
                req.modules
            },
            created_at: Utc::now(),
        })
    }

    async fn delete_user(&self, id: &str) -> Result<(), IdentityError> {
        if id == "admin" {
            return Err(IdentityError::Conflict(
                "No es pot eliminar el compte administrador principal".into(),
            ));
        }
        let q = "mutation DeleteUser($userId: String!) { deleteUser(userId: $userId) { ok } }";
        let _ = self.graphql(q, json!({ "userId": id })).await?;
        Ok(())
    }

    async fn set_user_password(
        &self,
        _username: &str,
        _password: &str,
    ) -> Result<(), IdentityError> {
        Ok(())
    }

    async fn verify_credentials(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Option<BitxuUser>, IdentityError> {
        let url = format!("{}/auth/simple/login", self.base_url);
        let resp = self
            .client
            .post(&url)
            .json(&json!({ "username": username, "password": password }))
            .send()
            .await
            .map_err(|e| IdentityError::Backend(format!("Error connectant amb LLDAP: {e}")))?;
        if !resp.status().is_success() {
            return Ok(None);
        }
        let users = self.list_users().await?;
        Ok(users
            .into_iter()
            .find(|u| u.username == username.trim().to_lowercase()))
    }
}

pub fn build_identity_from_env() -> Arc<dyn IdentityDirectory> {
    if let Some(url) = env::var("BITXU_LLDAP_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        let user = env::var("BITXU_LLDAP_ADMIN_USER").unwrap_or_else(|_| "admin".into());
        let pass = env::var("BITXU_LLDAP_ADMIN_PASS").unwrap_or_else(|_| "bitxu-dev-admin".into());
        Arc::new(LldapDirectory::new(url, user, pass))
    } else {
        Arc::new(SimulatedDirectory::default())
    }
}
