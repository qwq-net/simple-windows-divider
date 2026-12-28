//! 標準スナップの退避情報（無効化する前の元の値）の型と読み書き（Win32 非依存）。
//!
//! 無効化したまま異常終了しても次回起動時に元へ戻せるように、ファイルへ保存しておく。

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::ConfigError;

/// 無効化前の元の値。復元に必要な分だけ持つ。
///
/// TOML は配列の要素として「値なし」を表せないため、元から無かった Snap Assist 系の値は名前だけを別の一覧に持つ。
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SnapBackup {
    /// `WindowArrangementActive`（"0"/"1"）の元値。値が無ければ `None`。
    pub window_arranging: Option<String>,
    /// Snap Assist 系 DWORD のうち、元からあった値の (名前, 元値)。
    pub snap_assist: Vec<(String, u32)>,
    /// Snap Assist 系 DWORD のうち、元から無かった値の名前（復元時に削除する）。旧版のファイルには無い。
    #[serde(default)]
    pub snap_assist_missing: Vec<String>,
}

impl SnapBackup {
    /// Snap Assist 系の値 `name` の元の状態を記録する。`value` が `None` なら「元から無かった」として残す。
    pub fn record_assist(&mut self, name: &str, value: Option<u32>) {
        match value {
            Some(v) => self.snap_assist.push((name.to_string(), v)),
            None => self.snap_assist_missing.push(name.to_string()),
        }
    }
}

/// `path` の退避情報を読み込む。ファイルが無ければ `Ok(None)`（＝無効化したまま終了していない）。
///
/// 読み取れない・解釈できないファイルは `Err`。空のファイルも退避情報とはみなさず `Err` にする。
pub fn load(path: &Path) -> Result<Option<SnapBackup>, ConfigError> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map(Some).map_err(ConfigError::Parse),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// `backup` を `path` へ原子的に保存する。副作用: ファイルシステムへの書き込み。
pub fn save(path: &Path, backup: &SnapBackup) -> Result<(), ConfigError> {
    let text = toml::to_string(backup).map_err(ConfigError::Serialize)?;
    crate::logic::fsutil::atomic_write(path, text.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// テスト毎に固有の一時ファイルのパスを返す。前回の残りは消しておく。
    fn temp_file(tag: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("windows-divider-snap-{tag}.toml"));
        let _ = fs::remove_file(&path);
        path
    }

    /// 元から無い値が混ざっていても保存でき、読み戻すと一致する。
    #[test]
    fn roundtrips_with_missing_values() {
        let path = temp_file("missing-values");
        let mut backup = SnapBackup { window_arranging: Some("1".into()), ..Default::default() };
        backup.record_assist("SnapAssist", Some(1));
        backup.record_assist("SnapFill", None);
        save(&path, &backup).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded, backup);
        assert_eq!(loaded.snap_assist, vec![("SnapAssist".to_string(), 1)]);
        assert_eq!(loaded.snap_assist_missing, vec!["SnapFill".to_string()]);
        let _ = fs::remove_file(&path);
    }

    /// 何も値が無かった環境（すべて未設定）でも保存できる。
    #[test]
    fn roundtrips_when_nothing_was_set() {
        let path = temp_file("nothing-set");
        let mut backup = SnapBackup::default();
        backup.record_assist("SnapAssist", None);
        save(&path, &backup).unwrap();
        assert_eq!(load(&path).unwrap(), Some(backup));
        let _ = fs::remove_file(&path);
    }

    /// 旧版が残したファイル（`snap_assist_missing` が無い）も読める。
    #[test]
    fn loads_file_written_by_older_version() {
        let path = temp_file("older-version");
        fs::write(&path, "window_arranging = \"1\"\nsnap_assist = [[\"SnapAssist\", 1], [\"SnapFill\", 0]]\n").unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.window_arranging.as_deref(), Some("1"));
        assert_eq!(loaded.snap_assist, vec![("SnapAssist".to_string(), 1), ("SnapFill".to_string(), 0)]);
        assert!(loaded.snap_assist_missing.is_empty());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn absent_file_is_none_and_broken_file_is_error() {
        let path = temp_file("absent-or-broken");
        assert_eq!(load(&path).unwrap(), None);
        for broken in ["", "not toml ["] {
            fs::write(&path, broken).unwrap();
            assert!(matches!(load(&path), Err(ConfigError::Parse(_))), "{broken:?} should be rejected");
        }
        let _ = fs::remove_file(&path);
    }
}
