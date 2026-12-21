# COSM-LANG-P0-DESIGN-AUDIT-001 差分監査報告書

## 1. 監査概要

| 項目 | 内容 |
|---|---|
| WORK_ID | `COSM-LANG-P0-DESIGN-AUDIT-001` |
| 作成日 | 2026-12-22 JST |
| リポジトリ | `/mnt/thpdoc/Develop/COSM-Lang` |
| GitHub | `elementary-particles-Man/COSM-Lang` |
| 基準commit | `27e73cc` |
| 工程 | 設計監査 |
| 実装状態 | 新規言語仕様実装は未着手。現行実装を基準とする |
| 設計方針 | 基本設計の目的を縮小しない |
| 適用範囲 | 旧THP-TCP通信仕様をCOSM-Lang言語体系全体と同一視しない |

## 2. 登録済み正本候補と現行 COSM-LangP 資産の全体対応表

### 2.1 正本候補

| 種別 | ファイル | 識別 | 規模 |
|---|---|---|---|
| 基本設計 | `docs/design/COSM-Lang-Basic-Design-Rev0-Draft.md` | `COSM-LANG-BD` / Rev.0 Draft | 539行 |
| ロードマップ | `docs/design/COSM-Lang 総合開発ロードマップ.md` | Rev.0 Draft | 849行 |

### 2.2 索引更新

| ファイル | 内容 |
|---|---|
| `docs/design/README.md` | 設計文書索引 |
| `docs/roadmap/COSM-Lang-Master-Roadmap-Index.md` | ロードマップ索引 |

### 2.3 現行資産

| 資産 | 内容 |
|---|---|
| `fixed-tokens-v1.0.1.json` | 1..19、context 128..255 |
| `phase0-flags-v1.0.json` | 4B header、`F_CONT`/`F_LAST`/`F_ENC`、frag_hdr 19B、AES-256-GCM |
| `cbor-fields-v1.0.json` | deterministic CBOR、`indefinite_length=false` |
| `THP-TCP-v1.0.3-Addendum.md` | 通信仕様追補 |
| `THP-TCP-Preflight-JSON-v1.md` | PROPOSED |
| `semantic-definitions-v1.json` | 意味定義 |
| `semantic-dictionary-v2.json` | `g:1`、7カテゴリ `pol,act,asm,eth,aff,cfm,rel` |
| `Manifest v2` | 15ファイル SHA-256 15/15 PASS |
| `src/cosm_langp/` | COSM-LangP 本体実装（crate `cosm_langp`） |
| `src/thp_tcp_translator/` | 互換 re-export 薄型クレート |
| `experiments/local-llm-photon-20261210/` | `UPDATE=0/9`記録 |

## 3. 重点8項目 詳細差分監査表

| # | 項目 | Rev.0 | 現行 | 判定 |
|---|---|---|---|---|
| 1 | WORD | 表層/定義/`(NamespaceID,ConceptID,Version/Epoch)`/CID/世代分離・上限なし | 1byte opcode（1..19）+ context 128..255（128語）+ 7固定カテゴリ | 通信opcodeと意味WORD空間を分離し、新規設計が必要 |
| 2 | ATTRIBUTE | 9分類+性別候補・未指定と中立/未知/無関心を区別 | `LiveStateDelta`/`Header`のタスク状態寄り固定フィールドのみ | 既存を継承しつつ、任意・スコープ付き属性を新規設計/拡張 |
| 3 | 任意階層 | 開始/終了明示・任意長/任意階層/スコープ継承 | 輸送`F_CONT`/`F_LAST`（`part_total: u8`最大255断片）・CBOR `indefinite_length=false` | 輸送断片化を継承。意味階層・スコープ規則は新規設計 |
| 4 | エスケープシーケンス | `UNIT_BEGIN/END`, `ATTR_BIND/SCOPE_ATTACH`, `ESC_META`, `QUOTE_RAW/UNQUOTE`, `NS_SWITCH`, `SILENCE_ACT`の6論理制御群 | 未定義（`ERROR`/`READ_THIS`/`SYNC_DELTA`/CBOR `unknown_key_policy: ignore`のみ） | 新規設計＋`v1.0.3`適用境界整理 |
| 5 | 不変カーネル | 境界・階層・引用・制御・未知・過去定義復元のみ最小固定 | Phase0/fixed token/CBOR/AES-GCM（輸送・暗号カーネル） | 輸送カーネルを継承しつつ、言語不変カーネルを分離・新規設計 |
| 6 | 可変意味空間 | 中央承認なしの新語・方言・分岐・休眠・復活 | 単一確定辞書hash交渉・`UPDATE=0/9`未成立 | 新規設計 |
| 7 | 辞書世代 | `NS0`/`NS1`/`NS2+`、CID、複数世代並存 | `g: 1`単一整数と`Manifest v2` SHA-256拘束 | 単一世代hash拘束を継承。多名前空間・複数世代は拡張/新規設計 |
| 8 | 意味変遷 | 誕生→普及→共有→休眠(COLD)→復活、HOT/WARM/COLD、二軸時間、SSSOM/Cambria候補 | 上書き禁止hash原則のみ | 原則を継承。代謝・復活は新規設計/追加研究 |

## 4. 7分類 差分監査マトリクス

### 4.1 既存実装をそのまま継承可能

| 区分 | 内容 |
|---|---|
| フレーム | Phase0 4Bフレーム・`F_CONT`/`F_LAST`/`F_ENC`・19B `frag_hdr` |
| 暗号 | X25519/HKDF-SHA256/AES-256-GCM（nonce再利用検出/rekey） |
| 形式 | deterministic CBOR |
| Bootstrap | `HELLO`/`HELLO_ACK`/`DICT_SNAPSHOT`/`DICT_ACK` |
| Manifest | Manifest v2 15ファイル SHA-256拘束 |
| PIG | profile 0（`pageindex2gpt-core` rev `fdaa073` 固定維持） |
| コード配置 | `src/cosm_langp/`＋互換クレート `src/thp_tcp_translator/` |
| 検証ベクタ | bootstrap 4/4、encrypted fragment 1/14 |

### 4.2 既存実装の拡張が必要

- `DICT_SNAPSHOT`/`semantic-dictionary-v2` の単一世代 `g` → 複数世代・名前空間対応
- `decode_dict_snapshot_pack_bound`
- `LiveStateDelta` 任意拡張
- `READ`/`SYNC`/`repair` 実E2E
- J0/C0 generic outer preflight orchestrator
- `part_total: u8`（255断片上限）の長大発話検討

### 4.3 既存仕様の修正が必要

- `THP-TCP-v1.0.3-Addendum.md`（「`LIVE_ACCEPTED`前は交換不可」「`domain_payload`はタスク要件時のみ」）とRev.0の自由会話・未知語許容との適用境界整理
- 旧wire契約は破壊せず、層・適用範囲を明示するAddendum/改訂が必要

### 4.4 新規設計が必要

- 言語不変カーネル
- WORD論理モデルと `(NamespaceID,ConceptID,Version/Epoch)`/CID
- ATTRIBUTE 9分類・未指定区別・スコープ規則
- 6論理制御群
- 初期英語辞書（NS0/NS1）
- 可変意味空間・方言並存・新語生成・HOT/WARM/COLD代謝・復活
- 会話原本と意味抽出の分離契約
- MLA接続仕様（P4工程）

### 4.5 独立機構として分離すべき

- COSM-OS、Tagger、COSM-DB、BRG-ECO/PIG、MLA（旧PIGとの責務照合はP0-03別工程）、COSM-PH、COSM-Relay、PHOTON、MCP、Strata、llama.cpp等推論基盤
- TASK-A（三体稼働研究）とTASK-B（言語研究）
- R-01（Muse Glimmer 1.5 30B稼働研究）

### 4.6 廃止候補

- 即時廃止なし
- 暫定 `english_to_frame`/`frame_to_english`・固定 `Header` 雛形はP3時に置換・整理候補
- 互換クレート `src/thp_tcp_translator/` は移行期間終了後に廃止検討

### 4.7 判断保留・追加研究が必要

- 論理表現4候補（直交修飾ストリーム/メタグラフ/意味素核+創発記号/二重射影対話グラフ）
- NSM 65意味素
- 物理表現（ASCII/任意長バイナリ/24bit Pixel/2Pixel u23+1bit/CBOR/Zstd/QOI）
- 性別属性の位置付け
- 疑似感情・疑似人格の有効性
- `SILENCE_ACT` 表現形式（オール0 vs 単一制御+属性）
- `UPDATE=0/9` モデル境界原因
- SSSOM/Cambria/Subjective Logic/Belnap四値論理

## 5. 旧 THP-TCP 仕様・実装との混同リスクと境界明示

- 1 byte opcode を語彙空間と混同しない
- `LIVE_ACCEPTED` ゲートを自由会話へ無条件適用しない
- 通信成功/Rust 20 tests PASS/Manifest v2 15/15 PASS ≠ COSM-Lang言語体系完成・意味理解成功
- J0/C0・PIG profile 1・実AI間E2Eは未成立

## 6. 総合基本設計書 Rev.1 策定に向けた提言・次工程

- P0-03 MLA現行実装・責務照合の実施
- `v1.0.3` 適用境界整理
- Rev.1承認後のP2総合詳細設計書着手
- R-01 `Muse Glimmer 1.5 30B` は本監査でもローカルワーカーとして稼働確認済み
