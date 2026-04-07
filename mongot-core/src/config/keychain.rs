//! Keychain 密码存储

use crate::error::{Error, Result};
use keyring::Entry;

/// Keychain 适配器 trait
pub trait KeychainAdapter: Send + Sync {
    fn get_password(&self, service: &str, account: &str) -> Result<Option<String>>;
    fn set_password(&mut self, service: &str, account: &str, password: &str) -> Result<()>;
    fn delete_password(&mut self, service: &str, account: &str) -> Result<()>;
}

/// macOS/Windows/Linux 原生 Keychain 实现
pub struct NativeKeychain {
    service_name: String,
}

impl NativeKeychain {
    pub fn new(service_name: impl Into<String>) -> Self {
        Self {
            service_name: service_name.into(),
        }
    }

    pub fn for_mongot() -> Self {
        Self::new("mongot")
    }
}

impl KeychainAdapter for NativeKeychain {
    fn get_password(&self, account: &str, _service: &str) -> Result<Option<String>> {
        let entry = Entry::new(&self.service_name, account)
            .map_err(|e| Error::new(crate::error::ErrorCode::KeychainError, e.to_string()))?;

        match entry.get_password() {
            Ok(password) => Ok(Some(password)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(Error::new(crate::error::ErrorCode::KeychainError, e.to_string())),
        }
    }

    fn set_password(&mut self, account: &str, _service: &str, password: &str) -> Result<()> {
        let entry = Entry::new(&self.service_name, account)
            .map_err(|e| Error::new(crate::error::ErrorCode::KeychainError, e.to_string()))?;

        entry.set_password(password)
            .map_err(|e| Error::new(crate::error::ErrorCode::KeychainError, e.to_string()))
    }

    fn delete_password(&mut self, account: &str, _service: &str) -> Result<()> {
        let entry = Entry::new(&self.service_name, account)
            .map_err(|e| Error::new(crate::error::ErrorCode::KeychainError, e.to_string()))?;

        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Error::new(crate::error::ErrorCode::KeychainError, e.to_string())),
        }
    }
}

/// 简化的内存密码存储 (用于测试/开发)
pub struct MemoryKeychain {
    passwords: std::collections::HashMap<(String, String), String>,
}

impl MemoryKeychain {
    pub fn new() -> Self {
        Self {
            passwords: std::collections::HashMap::new(),
        }
    }
}

impl Default for MemoryKeychain {
    fn default() -> Self {
        Self::new()
    }
}

impl KeychainAdapter for MemoryKeychain {
    fn get_password(&self, service: &str, account: &str) -> Result<Option<String>> {
        Ok(self.passwords.get(&(service.to_string(), account.to_string())).cloned())
    }

    fn set_password(&mut self, service: &str, account: &str, password: &str) -> Result<()> {
        self.passwords.insert((service.to_string(), account.to_string()), password.to_string());
        Ok(())
    }

    fn delete_password(&mut self, service: &str, account: &str) -> Result<()> {
        self.passwords.remove(&(service.to_string(), account.to_string()));
        Ok(())
    }
}

/// 连接凭据管理
pub struct CredentialManager {
    keychain: std::cell::RefCell<Box<dyn KeychainAdapter>>,
}

impl CredentialManager {
    pub fn new(use_native: bool) -> Self {
        let keychain: Box<dyn KeychainAdapter> = if use_native {
            Box::new(NativeKeychain::for_mongot())
        } else {
            Box::new(MemoryKeychain::new())
        };

        Self { keychain: std::cell::RefCell::new(keychain) }
    }

    /// 保存连接密码
    pub fn save_password(&self, connection_id: &str, password: &str) -> Result<()> {
        self.keychain.borrow_mut().set_password("mongot", connection_id, password)
    }

    /// 获取连接密码
    pub fn get_password(&self, connection_id: &str) -> Result<Option<String>> {
        self.keychain.borrow().get_password("mongot", connection_id)
    }

    /// 删除连接密码
    pub fn delete_password(&self, connection_id: &str) -> Result<()> {
        self.keychain.borrow_mut().delete_password("mongot", connection_id)
    }
}