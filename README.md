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

```bash
# DE440 バイナリ生成（初回のみ）
cd ../rekichu
cargo run -p convert-de440 --release
cd ../lunar-rekichu-calendar

# 起動
cargo run --bin app
```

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

```bash
cd ../rekichu && cargo run -p convert-de440 --release
cd ../lunar-rekichu-calendar && cargo run --bin app
```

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
