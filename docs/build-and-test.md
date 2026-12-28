# ビルドとテスト

実行ファイルのビルド、テスト、CI とリリースの手順を説明します。開発時の基本的な操作は [go-task](https://taskfile.dev) から実行できます。

| コマンド | 内容 |
|---|---|
| `task test` | `cargo test` を実行します。 |
| `task lint` | clippy を既定のターゲットと windows-gnu で実行します。 |
| `task ci` | CI と同じく、test と lint を実行します。 |
| `task build` | リリースビルドを実行します。 |
| `task build-win` | WSL2 から Windows 用のリリースビルドを実行します。`mt.exe` がない環境では、マニフェストを埋め込まずにビルドします。 |
| `task version` | `Cargo.toml` のバージョンを表示します。 |

## ビルド

### Windows でのビルド

MSVC ツールチェーンでビルドします。

```powershell
rustup toolchain install stable
cargo build --release
```

`target\release\windows-divider.exe` が生成されます。トレイに常駐する GUI アプリであり、リリースビルドではコンソールウィンドウを表示しません。

### WSL2 からのビルド

WSL2 や Linux からは cargo-xwin を使用して MSVC 向けにリンクできます。必要な Windows SDK は自動で取得されます。

```bash
cargo install cargo-xwin
rustup target add x86_64-pc-windows-msvc
cargo xwin build --release --target x86_64-pc-windows-msvc
```

### マニフェスト

`build.rs` は Windows ターゲットのビルドで、Per-Monitor v2 DPI awareness とロングパスへの対応を宣言したアプリケーションマニフェストを実行ファイルに埋め込みます。

クロスビルド環境に `mt.exe`（マニフェストツール）がない場合はリンクに失敗しますが、環境変数 `WINDIVIDER_SKIP_MANIFEST=1` を指定すると、マニフェストなしでリンクできます。DPI awareness は実行時にも設定するため、この方法で作成した実行ファイルも動作します。Windows 上の MSVC ビルドでは通常どおり埋め込まれます。

### アイコン

`build.rs` は MSVC ターゲットのビルドで `assets/icon/icon.ico` も実行ファイルに埋め込みます。エクスプローラーとトレイには、同じアイコンが表示されます。`x86_64-pc-windows-gnu` でリンクした実行ファイルには埋め込まれず、トレイアイコンも表示されません。

アイコンの原画は `assets/icon/` の SVG です。小さいサイズでも輪郭が鮮明に表示されるよう、基準のドット数ごとにファイルを分けています。原画を変更した場合は、次の対応に従って各サイズを書き出し、`icon.ico` を再作成します。

| 原画 | 書き出すサイズ |
|---|---|
| `icon-16.svg` | 16、32、64、256 |
| `icon-20.svg` | 20、40 |
| `icon-24.svg` | 24、48 |

## テスト

### ユニットテストと lint

座標計算、グリッド操作、ホットキーの解析、設定の入出力は Win32 に依存しない純ロジックであり、どの OS でもテストを実行できます。

```bash
cargo test
cargo clippy --all-targets
```

### Windows 依存コードの確認

`#[cfg(windows)]` で区切られた Windows 依存のコードも、Windows ターゲットを指定すれば Linux から型チェックと lint を実行できます。リンクを行わないため mingw は不要です。

```bash
rustup target add x86_64-pc-windows-gnu
cargo check --target x86_64-pc-windows-gnu
cargo clippy --target x86_64-pc-windows-gnu
```

### 実機での確認

純ロジック以外の動作は Windows 11 の実機でのみ確認できます。変更後は次の項目を確認してください。

1. 二重に起動した場合、2 つ目がただちに終了する。
2. 機能 A：画面端へドラッグしてもスナップしない。トレイメニューの「終了」を選択すると、元の設定に戻る。異常終了した場合は、次回の起動時に復元される。
3. 機能 B：各ホットキーで、タスクバーを除く作業領域に正しく配置される。同時押しで横幅の最大化、高さの最大化、全画面表示ができる。`Shift` を加えた矢印で半分のサイズになる。
4. DPI の異なるモニタ（100% と 150%）を併用しても、矩形がずれない。
5. 最大化中のウィンドウでホットキーを押すと、通常の状態に戻ってからグリッドに配置される。
6. 設定 TOML を保存すると自動で反映される。トレイメニューの各操作（有効の切り替え、再読み込み、自動起動、終了）が機能する。
7. アンチチートへの配慮として、全画面のゲームの実行中、除外した実行ファイル、昇格したウィンドウには操作を行わず、クラッシュもしない。

## CI とリリース

GitHub Actions に、CI 用とリリース用の 2 つのワークフローを用意しています。

### CI

`.github/workflows/ci.yml` は `main` への push と PR で実行されます。ubuntu では `cargo test` に加えて、既定のターゲットと `x86_64-pc-windows-gnu` に対する clippy を実行します。windows では `cargo build --release` により、マニフェストの埋め込みを含む実際の MSVC ビルドに問題がないことを確認します。

### リリース

`.github/workflows/release.yml` は `main` への push で `Cargo.toml` の `version` を読み取り、そのバージョンの Release がまだ存在しない場合に、タグ `vX.Y.Z` を作成してリリースします。通常のリリースは `Cargo.toml` の `version` を更新して `main` に push すれば完了します。

`v*.*.*` 形式のタグの push でも起動し、その場合はタグとバージョンの一致を検証します。タグを明示的に作成するには `task release` を使用します。このコマンドは、作業ツリーに未コミットの変更がなく、同名のタグが存在しない場合に限り、`v<version>` タグを作成して push します。

いずれの経路でも、同じバージョンの Release がすでに存在する場合は何も行いません。

### 配布物

成果物は zip（`windows-divider-vX.Y.Z-x86_64-pc-windows-msvc.zip`）で、SHA256 のファイルを併せて公開します。リリースノートは自動で生成され、`v1.1.0-rc.1` のようにハイフンを含むタグは prerelease として扱われます。

配布物には署名していません。SmartScreen の初回警告と SHA256 の照合に関する利用者向けの説明は、[README](../README.md) に記載しています。

依存ライブラリのライセンス表示は現時点では同梱していません。必要になった場合は、`cargo about` などで `THIRD-PARTY-NOTICES.txt` を生成して zip に含めます。
