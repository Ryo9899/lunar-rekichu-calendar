# lunar-rekichu-calendar

**Japanese** | [English](#english)

旧暦・暦注付きカレンダーWebアプリ（Rust / Axum / HTMX）

---

## 概要

JPL DE440天体暦を用いて旧暦を精密に算出し、旧暦・六曜・干支・宿・節気・祝日を月カレンダーとして表示するWebアプリです。
データベース不使用。旧暦と暦注は[`rekichu`](https://github.com/Ryo9899/rekichu)クレートがリクエストごとに計算し、祝日は内閣府のCSVから取ります。

- 表示できる範囲: 1583年1月〜2648年12月（グレゴリオ暦の期間だけ。2649年の旧暦には2650年の冬至が要り、DE440の範囲を超えるため）
- 祝日: 1955年〜2027年11月23日（内閣府のCSVにある期間）。それより後の祝日は表示されません。

---

## 技術スタック

| 役割 | 技術 |
|------|------|
| Webフレームワーク | [Axum](https://github.com/tokio-rs/axum) |
| テンプレートエンジン | [Askama](https://github.com/djc/askama) |
| フロントエンド | [HTMX](https://htmx.org)・カスタムCSS |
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
# プロジェクト親ディレクトリ（rekichuとこのリポジトリが並んでいるディレクトリ）で実行
docker build -f lunar-rekichu-calendar/Dockerfile -t lunar-rekichu-calendar .
docker run -p 8080:8080 lunar-rekichu-calendar
```

### URL

ポート8080で待ち受けます。

| URL | 内容 |
|---|---|
| `http://localhost:8080/calendar/{年}/{月}` | 月のカレンダー（例: `/calendar/2025/7`）。範囲外の年月は400 |
| `http://localhost:8080/health` | ヘルスチェック（200を返す） |

### 祝日のデータを更新する

祝日は`data/syukujitsu.csv`をビルド時に埋め込んでいます。内閣府が新しい年の祝日を公表したら、CSVを取り直してビルドし直してください。内閣府のCSVはShift_JISなので、UTF-8に変換して置きます。

```bash
curl -s https://www8.cao.go.jp/chosei/shukujitsu/syukujitsu.csv | iconv -f CP932 -t UTF-8 > data/syukujitsu.csv
```

---

## ライセンス

MIT

---

## クレジット

- 天体暦データ: NASA/JPL Solar System Dynamics. [JPL Planetary and Lunar Ephemerides](https://ssd.jpl.nasa.gov/planets/eph_export.html)（DE440）。rekichuが埋め込むデータを使います。
    - JPLはこのサイトのデータをパブリックドメインとみなしています（[FAQ](https://ssd.jpl.nasa.gov/faq.html)）。
    - NASA/Caltech/JPLが推奨するものではありません。
- 祝日データ: 内閣府「[国民の祝日について](https://www8.cao.go.jp/chosei/shukujitsu/gaiyou.html)」の[CSV](https://www8.cao.go.jp/chosei/shukujitsu/syukujitsu.csv)（UTF-8に変換）
- 開発支援: [Claude](https://claude.ai)（Anthropic）による設計・実装補助

---

<a name="english"></a>

# lunar-rekichu-calendar (English)

A Japanese lunisolar calendar web app built with Rust, Axum, and HTMX.

Displays a monthly calendar with lunar dates, rokuyou, eto, shuku, solar terms, and public holidays. The lunar dates and annotations are computed on each request by the [`rekichu`](https://github.com/Ryo9899/rekichu) crate, and the holidays come from the Cabinet Office CSV. No database required.

- Range: January 1583 to December 2648 (Gregorian years only; the lunar year 2649 needs the winter solstice of 2650, which is outside DE440)
- Holidays: 1955 to 2027-11-23 (the period in the Cabinet Office CSV). Later holidays are not shown.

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
# Run from the parent directory (where rekichu and this repository sit side by side)
docker build -f lunar-rekichu-calendar/Dockerfile -t lunar-rekichu-calendar .
docker run -p 8080:8080 lunar-rekichu-calendar
```

### URLs

The app listens on port 8080.

| URL | Content |
|---|---|
| `http://localhost:8080/calendar/{year}/{month}` | Monthly calendar (e.g. `/calendar/2025/7`). Out-of-range months return 400 |
| `http://localhost:8080/health` | Health check (returns 200) |

### Updating the holiday data

The holidays are embedded from `data/syukujitsu.csv` at build time. When the Cabinet Office publishes a new year, fetch the CSV again and rebuild. The Cabinet Office CSV is Shift_JIS, so convert it to UTF-8.

```bash
curl -s https://www8.cao.go.jp/chosei/shukujitsu/syukujitsu.csv | iconv -f CP932 -t UTF-8 > data/syukujitsu.csv
```

## License

MIT

## Credits

- Ephemeris data: NASA/JPL Solar System Dynamics. [JPL Planetary and Lunar Ephemerides](https://ssd.jpl.nasa.gov/planets/eph_export.html) (DE440), as embedded by rekichu. JPL considers the data on its site public domain ([FAQ](https://ssd.jpl.nasa.gov/faq.html)). Use of these data does not imply NASA/Caltech/JPL endorsement.
- Public holiday data: [CSV](https://www8.cao.go.jp/chosei/shukujitsu/syukujitsu.csv) from the Cabinet Office of Japan's "[National Holidays](https://www8.cao.go.jp/chosei/shukujitsu/gaiyou.html)" page (converted to UTF-8)
- Development assisted by [Claude](https://claude.ai) (Anthropic)
