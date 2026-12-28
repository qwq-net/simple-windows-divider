//! ウィンドウ配置の純ロジック（Win32 非依存）。
//!
//! - [`geometry`] — 矩形型 [`geometry::Rect`] と分割プリミティブ。
//! - [`grid`] — 分割数 [`grid::Grid`] と占有範囲 [`grid::GridSpan`]、矩形との相互変換。
//! - [`arrow`] — 矢印キーの方向 [`arrow::Direction`] と、占有範囲を動かす操作。
//! - [`monitor`] — 隣接モニタの判定。

pub mod arrow;
pub mod geometry;
pub mod grid;
pub mod monitor;
