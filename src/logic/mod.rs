//! 純ロジック層（全プラットフォーム共通・ユニットテスト対象）。
//!
//! 座標計算・ホットキー文字列のパース・設定の読み書きなど、`windows` クレートに依存しない処理だけを置く。
//! 自前の中立型（[`layout::geometry::Rect`] や [`hotkey::Modifiers`] など）だけを受け渡しし、`HWND` や
//! `HOT_KEY_MODIFIERS` といった Win32 型との変換は `win` 層が担う。

pub mod action;
pub mod config;
pub mod fsutil;
pub mod hotkey;
pub mod layout;
pub mod window_style;

#[cfg(test)]
mod test_dir;
