//! ビルドスクリプト: Windows ターゲットのとき Per-Monitor v2 DPI awareness と
//! ロングパス対応を宣言したアプリケーションマニフェストと、アイコンを実行ファイルへ埋め込む。
//!
//! 注意: build.rs はビルドホスト上で動くため、ターゲット OS は `CARGO_CFG_WINDOWS` で判定する
//! （`cfg!(windows)` はホストを指してしまう）。

use std::path::{Path, PathBuf};
use std::{env, fs};

const ICON_FILE: &str = "assets/icon/icon.ico";

/// アイコンのリソース番号。トレイが同じ番号で読み込む（`src/app/tray.rs` の `ICON_RESOURCE_ID`）。
const ICON_RESOURCE_ID: u16 = 1;

fn main() {
    // クロス環境で mt.exe（マニフェストツール）が無いとリンクできないため、検証用に埋め込みを
    // 無効化できる逃げ道を用意する（実機 Windows/MSVC では mt.exe があるため通常は埋め込む）。
    let skip_manifest = env::var_os("WINDIVIDER_SKIP_MANIFEST").is_some();
    if env::var_os("CARGO_CFG_WINDOWS").is_some() && !skip_manifest {
        use embed_manifest::manifest::{DpiAwareness, Setting};
        use embed_manifest::{embed_manifest, new_manifest};

        embed_manifest(
            new_manifest("WindowsDivider")
                .dpi_awareness(DpiAwareness::PerMonitorV2)
                .long_path_aware(Setting::Enabled),
        )
        .expect("unable to embed application manifest");
    }
    // リンカへ `.res` を直接渡せるのは MSVC 形式だけ。windows-gnu は型チェックと lint にしか使わないため対象にしない。
    if env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|target_env| target_env == "msvc") {
        let res = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR")).join("icon.res");
        let ico = fs::read(ICON_FILE).expect("unable to read the icon file");
        fs::write(&res, icon_resources(&ico)).expect("unable to write the icon resource");
        link_to_bins(&res);
    }
    println!("cargo::rerun-if-changed={ICON_FILE}");
    println!("cargo::rerun-if-changed=build.rs");
    // 宣言しないと環境変数の変化で build.rs が再実行されず、キャッシュ済みのマニフェスト埋め込み
    // リンク引数が残って WINDIVIDER_SKIP_MANIFEST の切り替えが効かない。
    println!("cargo::rerun-if-env-changed=WINDIVIDER_SKIP_MANIFEST");
}

/// 実行ファイルのリンクにだけ `file` を加える。
fn link_to_bins(file: &Path) {
    println!("cargo::rustc-link-arg-bins={}", file.display());
}

/// `.ico` の内容を、リソースコンパイラが出力するのと同じ `.res` 形式へ変換する。
///
/// 収録されている各サイズの画像と、それらを束ねる [`ICON_RESOURCE_ID`] 番のアイコンになる。`ico` が `.ico` として
/// 読めなければパニックする（ビルドを失敗させる）。
fn icon_resources(ico: &[u8]) -> Vec<u8> {
    const RT_ICON: u16 = 3;
    const RT_GROUP_ICON: u16 = 14;
    const DIR_LEN: usize = 6;
    const ENTRY_LEN: usize = 16;

    let u16_at = |at: usize| u16::from_le_bytes(ico[at..at + 2].try_into().unwrap());
    let u32_at = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
    assert_eq!((u16_at(0), u16_at(2)), (0, 1), "not an .ico file");

    // 32 ビット形式の `.res` であることを示す空のリソースで始まる。
    let mut res = Vec::new();
    push_resource(&mut res, 0, 0, &[]);
    let mut group = ico[..DIR_LEN].to_vec();
    for id in 1..=u16_at(4) {
        let entry = DIR_LEN + ENTRY_LEN * (usize::from(id) - 1);
        let (len, offset) = (u32_at(entry + 8), u32_at(entry + 12));
        push_resource(&mut res, RT_ICON, id, &ico[offset..offset + len]);
        // ファイル内の位置の代わりに、画像のリソース番号を書く。
        group.extend_from_slice(&ico[entry..entry + 12]);
        group.extend_from_slice(&id.to_le_bytes());
    }
    push_resource(&mut res, RT_GROUP_ICON, ICON_RESOURCE_ID, &group);
    res
}

/// `.res` へリソースを 1 件追加する。種類 `kind` と名前 `id` は番号で指定し、言語は中立にする。
fn push_resource(res: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    const HEADER_LEN: u32 = 32;
    res.extend_from_slice(&(data.len() as u32).to_le_bytes());
    res.extend_from_slice(&HEADER_LEN.to_le_bytes());
    for number in [kind, id] {
        res.extend_from_slice(&[0xFF, 0xFF]);
        res.extend_from_slice(&number.to_le_bytes());
    }
    // データ版・メモリ属性・言語・版・特性はどれも既定値の 0。
    res.extend_from_slice(&[0; 16]);
    res.extend_from_slice(data);
    res.resize(res.len().next_multiple_of(4), 0);
}
