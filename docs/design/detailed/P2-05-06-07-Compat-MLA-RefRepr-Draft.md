# P2-05-06-07 互換性接続 / MLA接続契約 / 参照表現ドラフト

- 状態: Draft / 未承認・未実装
- 対象: P2-05 互換性接続、P2-06 MLA接続契約、P2-07 参照表現ドラフト

## P2-05 既存 THP-TCP 互換性接続

### 既存接続

- 既存 `J0 -> C0 -> T0 -> D0 -> L0`（`Preflight-JSON-v1.md`, PROPOSED）との接続を前提とする。
- 既存資産を保全する:
  - `src/cosm_langp/`
  - `src/thp_tcp_translator/`
  - `Manifest v2`（15/15 PASS）
  - `pageindex2gpt-core` rev `fdaa073`

### プロファイル境界

- Strict Transport / Task Profile と Open Discourse Profile（提案）のネゴシエーション境界を定義する。
- 境界外の拡張は、既存接続の互換性を損なわない範囲に限定する。

### 輸送断片化

- 輸送断片化 `part_total: u8`（255断片上限）を適用する。
- 長大発話時は、断片上限超過の回避と再構成の決定論性を検証する。

## P2-06 MLA接続契約案

- 対象: `MemLib2AI` (`http://127.0.0.1:18130/mcp`, API `mla-mcp-api-v1`)
- secretsは記載しない。

### 保存対象

- 会話原本（要約・抽出で上書きしない）
- 辞書定義原本・世代・意味変遷履歴
- 仮説・検証結果

### 利用ツール対応

| ツール | 引数・識別子 | 契約 |
|---|---|---|
| `mla_register` | `path`, `expected_sha256` | 登録時の内容一致を検証する |
| `mla_inspect` | `source_sha256` / `sha` | 登録内容の検査 |
| `mla_read` | `RAW`, `receipt.byte_len` vs `size_bytes` / `next_cursor` | 部分・全文を識別する |
| `mla_verify` | `expected_generation` | 世代一致を検証する |

### 障害・境界時契約

- `MemoryIdConflict`（別内容上書き拒否）
- `FORBIDDEN`（Tombstone済み再登録禁止）
- 世代不一致・破損検知時は fail-closed 停止する。

### 非接続時の成立

- MLA非接続でも COSM-Lang 単体の言語活動は成立させる。

## P2-07 参照表現形式ドラフト

- P3検証向けに、可読性・決定論・roundtrip検証容易性を優先する。
- 最終圧縮形式・Pixel / Zstd 採否は P7 で実施する。
