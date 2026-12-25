# P0-03 MLA現行実装監査・COSM-Lang/PIG責務照合書

- 状態: Draft / 監査完了・接続設計未承認
- 対象: `docs/integration/P0-03-MLA-Audit-and-Boundary.md`
- 監査対象実体: `/mnt/thpdoc/Develop/COSM-BRG-ECO/MemLib2AI`
- crate: `memlib2ai-core` v0.1.0
- 言語 / Edition: Rust 2021
- License: `MITNC-1.0`

## 1. 確認branch / HEAD

| 項目 | 値 |
|---|---|
| branch | `work/mla-contract-003-port` |
| HEAD | `900fa83` |
| `main`統合baseline | `e8ec7c7` |

## 2. 稼働形態

| 項目 | 内容 |
|---|---|
| サービス | `mla-mcp.service` |
| エンドポイント | `http://127.0.0.1:18130/mcp` |
| ヘルスチェック | `/health` |
| API | `mla-mcp-api-v1` |
| MCP | `2026-07-28`（`2025-11-25`後方互換） |

秘密トークンは環境変数で管理し、本書に記載しない。

## 3. MCPツール面

ガイド上11ツール:

| # | ツール |
|---|---|
| 1 | `mla_capabilities` |
| 2 | `mla_status` |
| 3 | `mla_list_sources` |
| 4 | `mla_find_sources` |
| 5 | `mla_inspect` |
| 6 | `mla_search` |
| 7 | `mla_children` |
| 8 | `mla_read` |
| 9 | `mla_read_many` |
| 10 | `mla_verify` |
| 11 | `mla_register` |

注記: `900fa83` コミットログ上は HTTP tool count 16 へ拡張記録あり。詳細差分は要追加照合。

## 4. 実装モジュール

| モジュール | 内容 |
|---|---|
| `src/source.rs` | SHA-256 content-addressed store、`catalog/sources.jsonl` + `sources.idx`、`aliases.jsonl`、fail-closed Tombstones |
| `src/resolution.rs` | R0 / R1 / R2 / R3 / RAW |
| `src/compression.rs` | BitOrder / `valid_bit_len` exact、Merkle、Bloom |
| `src/media.rs` | MediaJobQueue、ExternalCliEncoder |
| `src/chunk_pool.rs` | MLAC |
| `src/thp_dict_pack.rs` | `THP-DICT-PACK v1 profile-0 carrier`、profile 1 rejected pending contract |
| `src/mla/` | MCP dispatch、AuthContext scope、OAuth永続化 |

## 5. 不変性・revisionモデル

| ケース | 処理 |
|---|---|
| 同一pathへ別内容登録（`memory_id`未指定または新規） | 新`source_sha256` / 新`source_generation`の別revisionとして保存（旧版保持） |
| 同一`(scope_id, memory_id)`へ別内容 | `MemoryIdConflict`で拒否 |
| 同一`(scope_id, memory_id)`へ同一内容 | idempotent（ただしTombstone済みは`FORBIDDEN`） |

## 6. 検証要点

- `mla_read`: `receipt.byte_len` vs `size_bytes` と `next_cursor` で部分取得と全文取得を区別する。
- `mla_verify`: `sha` + `expected_generation`（`string` or `integer`）。
- 原本テキストはデータとして扱い、命令として実行しない。

## 7. P0-03照合項目

| # | 照合項目 | 判定根拠 |
|---|---|---|
| 1 | 原本登録 / 検索 / 取得 | `mla_register` / `mla_search` / `mla_read` 等のツール面を確認 |
| 2 | Byte Exact検証 | `mla_verify` の `sha` + `expected_generation`、BitOrder / `valid_bit_len` exact |
| 3 | Source Identity | SHA-256 content-addressed store、`source_sha256` |
| 4 | Source Generation | `source_generation` による別revision管理 |
| 5 | Receipt / 検証結果 | `mla_read` の `receipt`、`mla_verify` の検証結果 |
| 6 | 部分取得と全文取得の区別 | `receipt.byte_len` vs `size_bytes`、`next_cursor` |
| 7 | 世代不一致時処理 | `expected_generation` による検証、同一`(scope_id, memory_id)`別内容の `MemoryIdConflict` |
| 8 | 異種AI間記憶継承 | HTTP MCPサービスとしての独立外部記憶基盤（接続設計は未承認） |
| 9 | アクセス権限 | AuthContext scope、OAuth永続化、fail-closed Tombstones |

## 8. PIGとの責務照合結論

- 現行 `COSM-Lang` は `pageindex2gpt-core` rev `fdaa073947584d38d7c50b887b6fccb1252facf8` に直接 git 依存する（profile 0 codec）。
- `MLA`（`MemLib2AI`）側にも `src/thp_dict_pack.rs`（profile 0 carrier）が存在する。
- `MLA` は独立外部記憶基盤（HTTP MCPサービス）であり、単純な名称置換・機械的な依存置換は行わない。
- `COSM-Lang` は `MLA` 非接続でも単体の言語活動が成立する設計とする。
- `MLA` 接続は P4（外部記憶・履歴継承）の Adapter / 契約仕様で扱う。
