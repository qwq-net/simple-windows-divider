# windows-divider

Windows 標準のスナップをよりシンプルにした、ウィンドウ配置ツールです。`Ctrl+Alt` と矢印キーで、ウィンドウをグリッド上に配置します。

![Ctrl+Alt+矢印で、重なった 3 つのウィンドウを順にグリッドへ配置する様子](assets/demo.gif)

## 使い方

1. [Releases](https://github.com/intnqwq/simple-windows-divider/releases) から zip をダウンロードし、展開します。
2. `windows-divider.exe` を実行します。起動後はタスクトレイに常駐します。
3. 対象のウィンドウを選択し、次のキーで操作します。

画面は既定で 3 列 × 2 行のセルに分割されます。

| キー | 動作 |
|---|---|
| `Ctrl+Alt+矢印` | 矢印の方向へ 1 セル単位で配置を変更 |
| `Ctrl+Alt+Shift+矢印` | 半分のサイズに縮小し、矢印の方向へ配置 |
| `Ctrl+Alt+←→` を同時押し | 横幅を最大化 |
| `Ctrl+Alt+↑↓` を同時押し | 高さを最大化 |

分割数などの設定は、トレイアイコンの右クリックメニューから変更できます。詳細は [機能](docs/features.md) と [設定](docs/configuration.md) を参照してください。

## 補足

- 動作環境は Windows 11 です。管理者権限は不要です。
- 起動中は標準のスナップを無効化し、終了時に元の設定へ復元します。
- 配布物は署名していないため、初回起動時に SmartScreen の警告が表示される場合があります。「詳細情報」→「実行」の順に選択すると起動できます。zip の完全性は、Release に併置した `.sha256` との照合により確認できます。
- ゲームとの併用時にアンチチートで誤検知されないよう、文書化済みのユーザーモード Win32 API のみで構成しています。詳細は [アンチチート安全性](docs/anti-cheat.md) を参照してください。

## 開発者向け

ビルドには Windows と Rust 1.92 以降が必要です。

```powershell
cargo build --release
```

詳細は [ビルドとテスト](docs/build-and-test.md) と [設計](docs/architecture.md) を参照してください。

## ライセンス

[MIT](LICENSE)
