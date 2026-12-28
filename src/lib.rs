//! windows-divider
//!
//! Windows 11 常駐型ウィンドウ管理ユーティリティのライブラリクレート。
//!
//! 設計の要は「純ロジック」と「Win32 副作用」の分離で、層ごとにディレクトリを分けている:
//! - [`logic`] — 純ロジック層。`windows` クレートに一切依存せず、どのプラットフォームでも `cargo test` できる。
//! - `win` — Win32 を直接呼ぶポート層。
//! - `app` — メッセージループと、`logic` と `win` をつなぐ配線（トレイ・設定ファイルの監視を含む）。
//!
//! `win` と `app` は `#[cfg(windows)]` でゲートし、Windows ターゲットでのみコンパイルされる。

pub mod logic;

#[cfg(windows)]
pub mod app;
#[cfg(windows)]
pub mod win;
