//! sing-box JSON configuration generator.
//!
//! Translates the panel's database state (inbounds, clients, settings)
//! into a sing-box-compatible `config.json`.

use anyhow::Result;
use serde_json::{json, Value};

use crate::db::models::Inbound;

/// Generates a complete sing-box config from panel state.
pub struct SingBoxConfigGenerator;

impl SingBoxConfigGenerator {
    /// Generate the full sing-box config JSON.
    ///
    /// # Arguments
    /// * `inbounds` - All active inbounds from the database
    /// * `settings` - Panel settings (may contain routing rules, etc.)
    pub fn generate(
        inbounds: &[Inbound],
        _settings: &[(String, String)],
    ) -> Result<Value> {
        let singbox_inbounds: Vec<Value> = inbounds
            .iter()
            .filter(|ib| ib.enable)
            .filter_map(|ib| Self::inbound_to_singbox(ib))
            .collect();

        let config = json!({
            "log": {
                "level": "info"
            },
            "inbounds": singbox_inbounds,
            "outbounds": [
                {"type": "direct", "tag": "direct"},
                {"type": "block", "tag": "block"}
            ],
            "route": {
                "rules": [],
                "final": "direct"
            }
        });

        Ok(config)
    }

    /// Convert a panel inbound model to a sing-box inbound config.
    fn inbound_to_singbox(inbound: &Inbound) -> Option<Value> {
        let protocol = match inbound.protocol.to_lowercase().as_str() {
            "vless" => "vless",
            "vmess" => "vmess",
            "trojan" => "trojan",
            "shadowsocks" => "shadowsocks",
            "wireguard" => "wireguard",
            "hysteria" | "hysteria2" => "hysteria2",
            "tuic" => "tuic",
            "http" => "http",
            "socks" | "mixed" => "mixed",
            "mtproto" => "mtproto",
            "tunnel" => "tunnel",
            other => {
                tracing::warn!("Unknown protocol: {other}");
                return None;
            }
        };

        // Parse settings JSON from the database
        let settings: Value = serde_json::from_str(&inbound.settings).unwrap_or(json!({}));

        // Parse stream settings if present
        let transport: Value = inbound
            .stream_settings
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or(json!({}));

        let mut inbound_config = json!({
            "type": protocol,
            "tag": inbound.tag,
            "listen": inbound.listen.as_deref().unwrap_or("::"),
            "listen_port": inbound.port,
        });

        // Add protocol-specific settings
        match protocol {
            "vless" | "vmess" | "trojan" => {
                if let Some(users) = settings.get("clients").and_then(|c| c.as_array()) {
                    let clients: Vec<Value> = users
                        .iter()
                        .map(|u| {
                            json!({
                                "name": u.get("email").or(u.get("id")),
                                "uuid": u.get("uuid").or(u.get("id")),
                                "flow": u.get("flow"),
                            })
                        })
                        .collect();
                    inbound_config["users"] = json!(clients);
                }
            }
            "shadowsocks" => {
                if let Some(method) = settings.get("method") {
                    inbound_config["method"] = method.clone();
                }
                if let Some(password) = settings.get("password") {
                    inbound_config["password"] = password.clone();
                }
            }
            "hysteria2" => {
                if let Some(users) = settings.get("clients").and_then(|c| c.as_array()) {
                    let clients: Vec<Value> = users
                        .iter()
                        .map(|u| {
                            json!({
                                "name": u.get("email"),
                                "password": u.get("password").or(u.get("uuid")),
                            })
                        })
                        .collect();
                    inbound_config["users"] = json!(clients);
                }
            }
            "tuic" => {
                if let Some(users) = settings.get("clients").and_then(|c| c.as_array()) {
                    let clients: Vec<Value> = users
                        .iter()
                        .map(|u| {
                            json!({
                                "name": u.get("email"),
                                "uuid": u.get("uuid"),
                                "password": u.get("password"),
                            })
                        })
                        .collect();
                    inbound_config["users"] = json!(clients);
                }
            }
            "wireguard" => {
                if let Some(peers) = settings.get("clients").and_then(|c| c.as_array()) {
                    inbound_config["peers"] = json!(peers);
                }
            }
            _ => {}
        }

        // Apply transport settings
        if let Some(t_type) = transport.get("network").and_then(|n| n.as_str()) {
            match t_type {
                "ws" | "websocket" => {
                    let mut ws_settings = json!({
                        "type": "ws",
                        "path": transport.get("path"),
                    });
                    if let Some(headers) = transport.get("headers") {
                        ws_settings["headers"] = headers.clone();
                    }
                    inbound_config["transport"] = ws_settings;
                }
                "grpc" => {
                    inbound_config["transport"] = json!({
                        "type": "grpc",
                        "service_name": transport.get("serviceName"),
                    });
                }
                "httpupgrade" => {
                    inbound_config["transport"] = json!({
                        "type": "httpupgrade",
                        "path": transport.get("path"),
                    });
                }
                "splithttp" => {
                    inbound_config["transport"] = json!({
                        "type": "splithttp",
                        "path": transport.get("path"),
                    });
                }
                "tcp" | "raw" | "kcp" | "quic" => {
                    // These map to sing-box's native transport or are handled directly
                }
                _ => {
                    tracing::warn!("Unknown transport type: {t_type}");
                }
            }
        }

        // TLS settings
        if let Some(tls) = transport.get("security").and_then(|s| s.as_str()) {
            if tls == "tls" || tls == "reality" {
                let mut tls_config = json!({
                    "enabled": true,
                    "server_name": transport.get("serverName"),
                });

                if let Some(cert) = transport.get("certificateFile") {
                    tls_config["certificate_path"] = cert.clone();
                }
                if let Some(key) = transport.get("keyFile") {
                    tls_config["key_path"] = key.clone();
                }

                if tls == "reality" {
                    tls_config["reality"] = json!({
                        "enabled": true,
                        "handshake": transport.get("reality").and_then(|r| r.get("handshake")),
                        "server_name": transport.get("reality").and_then(|r| r.get("serverName")),
                        "private_key": transport.get("reality").and_then(|r| r.get("privateKey")),
                        "short_id": transport.get("reality").and_then(|r| r.get("shortIds")),
                    });
                }

                inbound_config["tls"] = tls_config;
            }
        }

        Some(inbound_config)
    }

    /// Write the config to disk at the configured path.
    pub async fn write_to_disk(
        config: &Value,
        path: &std::path::Path,
    ) -> Result<()> {
        let config_str = serde_json::to_string_pretty(config)?;
        tokio::fs::write(path, config_str).await?;
        Ok(())
    }
}
