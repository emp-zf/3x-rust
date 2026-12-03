-- Initial schema for 3x-rust (mirrors 3x-ui structure)
-- SQLite-compatible

CREATE TABLE IF NOT EXISTS users (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    username    TEXT NOT NULL UNIQUE,
    password    TEXT NOT NULL,
    login_epoch INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS inbounds (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id         INTEGER NOT NULL DEFAULT 1,
    protocol        TEXT NOT NULL,
    tag             TEXT NOT NULL DEFAULT '',
    port            INTEGER NOT NULL,
    listen          TEXT,
    settings        TEXT NOT NULL DEFAULT '{}',
    stream_settings TEXT,
    sniffing        TEXT,
    allocate        TEXT,
    remark          TEXT NOT NULL DEFAULT '',
    up              INTEGER NOT NULL DEFAULT 0,
    down            INTEGER NOT NULL DEFAULT 0,
    total           INTEGER NOT NULL DEFAULT 0,
    enable          INTEGER NOT NULL DEFAULT 1,
    expiry_time     INTEGER NOT NULL DEFAULT 0,
    client_stats    TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS clients (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    inbound_id  INTEGER NOT NULL REFERENCES inbounds(id) ON DELETE CASCADE,
    email       TEXT NOT NULL,
    uuid        TEXT NOT NULL,
    flow        TEXT,
    settings    TEXT,
    up          INTEGER NOT NULL DEFAULT 0,
    down        INTEGER NOT NULL DEFAULT 0,
    total       INTEGER NOT NULL DEFAULT 0,
    enable      INTEGER NOT NULL DEFAULT 1,
    expiry_time INTEGER NOT NULL DEFAULT 0,
    telegram_id INTEGER,
    sub_id      TEXT,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS hosts (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    inbound_id  INTEGER NOT NULL REFERENCES inbounds(id) ON DELETE CASCADE,
    remark      TEXT NOT NULL DEFAULT '',
    address     TEXT NOT NULL DEFAULT '',
    port        INTEGER NOT NULL DEFAULT 0,
    path        TEXT,
    sni         TEXT,
    host        TEXT,
    alpn        TEXT,
    fingerprint TEXT,
    security    TEXT,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS settings (
    id    INTEGER PRIMARY KEY AUTOINCREMENT,
    key   TEXT NOT NULL UNIQUE,
    value TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS api_tokens (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT NOT NULL UNIQUE,
    token      TEXT NOT NULL,
    scope      TEXT NOT NULL DEFAULT 'admin',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Default admin user (password: admin, must be changed on first login)
INSERT OR IGNORE INTO users (id, username, password) VALUES (1, 'admin', '$argon2id$v=19$m=65536,t=3,p=4$PLACEHOLDER');
