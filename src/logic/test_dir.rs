//! ファイル操作のテストで使う一時ディレクトリ。

use std::fs;
use std::path::{Path, PathBuf};

/// テスト毎に固有の空の一時ディレクトリ。Drop で中身ごと削除する。
pub struct TestDir(PathBuf);

impl TestDir {
    /// `tag` はテスト間で重複しない名前にする（並列に実行されるため）。
    pub fn new(tag: &str) -> TestDir {
        let dir = std::env::temp_dir().join(format!("windows-divider-test-{tag}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TestDir(dir)
    }

    /// ディレクトリ内のパス。ファイルは作らない。
    pub fn file(&self, name: impl AsRef<Path>) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
