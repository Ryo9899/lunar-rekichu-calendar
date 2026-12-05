# lunar-rekichu-calendar

**Japanese** | [English](#english)

旧暦・暦注付きカレンダー Web アプリ（Rust / Axum / HTMX）

---

## 概要

JPL DE440 天体暦を用いて旧暦を精密に算出し、旧暦・六曜・干支・宿・節気・祝日を月カレンダーとして表示する Web アプリです。
データベース不使用。すべての計算を [`rekichu`](https://github.com/Ryo9899/rekichu) クレートがリアルタイムに行います。

---

## 技術スタック

| 役割 | 技術 |
|------|------|
| Web フレームワーク | [Axum](https://github.com/tokio-rs/axum) |
| テンプレートエンジン | [Askama](https://github.com/djc/askama) |
| フロントエンド | [HTMX](https://htmx.org)・カスタム CSS |
| 旧暦算出 | [rekichu](https://github.com/Ryo9899/rekichu) |

---

## セットアップ

[rekichu](https://github.com/Ryo9899/rekichu)を、このリポジトリと同じディレクトリにcloneしておきます（`Cargo.toml`が`../rekichu`を参照しているため）。

```bash
# 起動（初回のビルドで、rekichuがDE440のデータ（約46MB）をダウンロードして埋め込みます）
cargo run --bin app
```

オフラインでビルドするときは、DE440のデータを置いたディレクトリを環境変数`REKICHU_DATA_DIR`に指定してください（詳しくはrekichuのREADME）。

### Docker

```bash
# プロジェクト親ディレクトリで実行
docker build -f lunar-rekichu-calendar/Dockerfile -t lunar-rekichu-calendar .
docker run -p 8080:8080 lunar-rekichu-calendar
```

---

## ライセンス

MIT

---

## クレジット

- 天体暦データ: [JPL DE440](https://ssd.jpl.nasa.gov/planets/eph_export.html)（NASA/JPL・パブリックドメイン）
- 祝日データ: 内閣府「国民の祝日について」
- 開発支援: [Claude](https://claude.ai)（Anthropic）による設計・実装補助

---

<a name="english"></a>

# lunar-rekichu-calendar (English)

A Japanese lunisolar calendar web app built with Rust, Axum, and HTMX.

Displays a monthly calendar with lunar dates, rokuyou, eto, shuku, solar terms, and public holidays — all computed in real time using the [`rekichu`](https://github.com/Ryo9899/rekichu) crate. No database required.

## Tech Stack

| Layer | Technology |
|-------|------------|
| Web framework | [Axum](https://github.com/tokio-rs/axum) |
| Template engine | [Askama](https://github.com/djc/askama) |
| Frontend | [HTMX](https://htmx.org) + custom CSS |
| Lunisolar calculation | [rekichu](https://github.com/Ryo9899/rekichu) |

## Quick Start

Clone [rekichu](https://github.com/Ryo9899/rekichu) next to this repository (`Cargo.toml` refers to `../rekichu`).

```bash
# On the first build, rekichu downloads and embeds the DE440 data (~46 MB)
cargo run --bin app
```

For offline builds, set `REKICHU_DATA_DIR` to a directory containing the DE440 data (see the rekichu README).

### Docker

```bash
# Run from the parent directory
docker build -f lunar-rekichu-calendar/Dockerfile -t lunar-rekichu-calendar .
docker run -p 8080:8080 lunar-rekichu-calendar
```

## License

MIT

## Credits

- Ephemeris data: [JPL DE440](https://ssd.jpl.nasa.gov/planets/eph_export.html) (NASA/JPL, public domain)
- Public holiday data: Cabinet Office of Japan
- Development assisted by [Claude](https://claude.ai) (Anthropic)
