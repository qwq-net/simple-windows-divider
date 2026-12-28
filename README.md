# windows-divider

Windows 標準のスナップをよりシンプルにしたツールです。`Ctrl+Alt` と矢印キーでウィンドウを並べます。

![Ctrl+Alt+矢印で、重なった 3 つのウィンドウを順にグリッドへ並べる様子](assets/demo.gif)

## 使い方

1. [Releases](https://github.com/qwq-net/simple-windows-divider/releases) から zip をダウンロードして展開します。
2. `windows-divider.exe` を実行すると、タスクトレイに常駐します。
3. 動かしたいウィンドウを選び、次のキーを押します。

| キー | 動作 |
|---|---|
| `Ctrl+Alt+矢印` | 矢印の方向へ 1 マスずつ寄せる |
| `Ctrl+Alt+Shift+矢印` | 半分のサイズにして矢印の方向へ寄せる |
| `Ctrl+Alt+←→` を同時押し | 横幅いっぱいに広げる |
| `Ctrl+Alt+↑↓` を同時押し | 高さいっぱいに広げる |

画面は既定で 3 列 × 2 行のマス目に分かれます。分割数などの設定は、トレイのアイコンを右クリックして変更できます。

詳しくは [機能](docs/features.md) と [設定](docs/configuration.md) を参照してください。

## 補足

- Windows 11 で動作します。管理者権限は要りません。
- 起動中は標準のスナップを無効化し、終了時に元へ戻します。
- 配布物は署名していないため、初回起動時に SmartScreen の警告が出ることがあります。その場合は「詳細情報」→「実行」で起動できます。zip は Release に併置した `.sha256` と照合できます。
- ゲームと併用してもアンチチートに弾かれないよう、文書化済みのユーザーモード Win32 API だけで構成しています。詳細は [アンチチート安全性](docs/anti-cheat.md) を参照してください。

## 開発者向け

Windows と Rust 1.92 以降でビルドできます。

```powershell
cargo build --release
```

詳しくは [ビルドとテスト](docs/build-and-test.md) と [設計](docs/architecture.md) を参照してください。

## ライセンス

[MIT](LICENSE)
