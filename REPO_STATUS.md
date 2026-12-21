# THP-TCP リポジトリ状況レポート（2026-12-22時点）

## 1. タイトル・概要

| 項目 | 内容 |
|---|---|
| 作成日 | 2026-12-22 (JST) |
| リポジトリパス | `/mnt/thpdoc/Develop/THP-TCP` |
| ブランチ | `main` |
| HEAD | `1495b0a` (`chore(license): apply MITNC-1.0 with org warranty-contract clause`) |
| origin との差分 | `origin/main` より ahead 6 commits |

## 2. Git 状況と直近の履歴

### 2.1 ブランチ状態

`main` は `origin/main` より 6 コミット先行している（未プッシュ状態）。

### 2.2 直近コミット（HEAD から降順）

| コミット | メッセージ |
|---|---|
| `1495b0a` (HEAD -> main) | chore(license): apply MITNC-1.0 with org warranty-contract clause |
| `b86fdab` | docs: organize THP-TCP as COSM-Lang |
| `fd5bcfe` (codex/remote-thp-main) | Merge remote-tracking branch 'refs/remotes/codex/remote-thp-main' |
| `33dc4c8` | feat(thp-tcp): bind PIG dictionary pack and semantic definitions |
| `e9ce2b9` | docs(thp-tcp): add PIG AI-efficiency dictionary profile |
| `5217d9f` | docs(thp-tcp): add PIG AI-efficiency dictionary profile |
| `e911782` (origin/main, origin/HEAD) | test(thp-tcp): record photon triad boundary evidence |
| `25fc189` | feat(thp-tcp): add encrypted fragment wire path |
| `7b5e6d7` | merge: preserve remote THP-TCP research history |
| `d747fae` | feat(thp-tcp): add phase0 crypto and interop fixtures |
| `251536e` | Separate local runtime and THP-TCP research tracking |
| `d07b633` | Evaluate QOI for Pixel dictionary compression |
| `8be71d8` | Record Pixel compression hypothesis experiment |
| `d38e16c` | docs: preserve local PHOTON THP-TCP development history |

### 2.3 `origin/main..HEAD` の主な変更（ahead 6）

| 対象 | 内容 |
|---|---|
| `LICENSE` | `MITNC-1.0`（`SPDX-License-Identifier: LicenseRef-MITNC-1.0`、Copyright (c) 2026 THP Labs (sole proprietorship)）を適用。README.md の License 欄は `(TODO: choose a license)` のまま未更新 |
| `docs/cosm-lang/` | 9文書を追加して THP-TCP を COSM-Lang として整理（406行追加） |
| `docs/spec/THP-TCP-PIG-AI-EFFICIENCY-v1.md` / `v2.md`、`docs/spec/THP-TCP-Preflight-JSON-v1.md`、`docs/spec/tables/` 内の PIG 辞書・セマンティック定義テーブル類、`docs/eval/THP-TCP-PIG-Dictionary-20261215.json`、`docs/eval/COSM-PIG-THPTCP-ACK-001-20261215.json` | PIG 辞書・セマンティック定義関連の追加 |
| `src/thp_tcp_translator/Cargo.toml` および `src/lib.rs` | PIG 辞書パック接続とセマンティック定義バインド（+118行） |

## 3. ディレクトリ構成・ファイル数

### 3.1 追跡ファイル数（`git ls-files` 実測）

| ディレクトリ | ファイル数 | 備考 |
|---|---|---|
| `src/` | 4 |  |
| `tests/` | 11 |  |
| `docs/` | 52 | COSM-Lang 整理時の棚卸し基準 43 から +9 |
| `experiments/` | 36 |  |
| `logs/` | 36 |  |
| `Olds/` | 521 | 旧資産退避先・現行正本ではない・基本触らない |

### 3.2 主要ディレクトリ概要

| ディレクトリ | 概要 |
|---|---|
| `src/` | Rust workspace member `src/thp_tcp_translator` のみ |
| `tests/` | interop 検証スクリプト等 |
| `docs/` | 仕様・設計文書。`docs/cosm-lang/` に 9文書を追加 |
| `experiments/` | 実験資産を含む |
| `logs/` | ログ |
| `Olds/` | 旧資産退避先 |

### 3.3 作業ツリー（未追跡ファイル、`git status -s -b`）

| パス | 内容 |
|---|---|
| `?? .codegraph/` | 未追跡 |
| `?? AGENTS.md` | 未追跡 |
| `?? docs/sessions/` | `THP-TCP-session-0001.md`、`THP-TCP-session-0002-domain-span.md`（`tests/interop/session_0001.json` / `session_0002_domain_span.json` 由来の生成物） |

## 4. 実装構成・依存関係

### 4.1 Rust workspace

| 項目 | 内容 |
|---|---|
| workspace member | `src/thp_tcp_translator` のみ |
| edition | `2024` |
| version | `0.1.0` |
| ソースファイル | `src/thp_tcp_translator/src/lib.rs`、`crypto.rs`、`main.rs` |

### 4.2 主な依存クレート

| クレート | バージョン / 出典 |
|---|---|
| `aes-gcm` | 0.10.3 |
| `hkdf` | 0.12.4 |
| `rand_core` | 0.6.4 |
| `sha2` | 0.10.9 |
| `x25519-dalek` | 2.0.1 |
| `pageindex2gpt-core` | git rev `fdaa073947584d38d7c50b887b6fccb1252facf8` |

### 4.3 CI

| 項目 | 内容 |
|---|---|
| ルート CI workflow | なし（`Olds/.github/` は退避資産） |

## 5. 検証結果（2026-12-22 実行）

| コマンド | 結果 |
|---|---|
| `cargo test --workspace --locked` | PASS（unit tests 20 passed, 0 failed, 0 ignored; main.rs 0 tests; doc-tests 0 tests） |
| `python3 tests/interop/verify_bootstrap_vectors.py` | `bootstrap_vectors=PASS cases=4` |
| `python3 tests/interop/verify_encrypted_fragment_vectors.py` | `encrypted_fragment_vectors=PASS cases=1 fragments=14` |

## 6. 仕様・実装・ロードマップの現状

### 6.1 PASS / 実装済み

| 項目 | 内容 |
|---|---|
| Phase0 frame / flags / CBOR / bootstrap | 実装済み |
| AES-GCM non-fragment / per-fragment path（X25519/HKDF/AES-GCM） | 実装済み |
| READ/SYNC/LIVE fixture（interop cases 6/6） | 実装済み |
| PIG profile 0 pack 接続（PIG commit `fdaa073`、THP 接続テスト2件） | 実装済み |
| semantic definition binding（Manifest v2 hash 検証） | 実装済み |

### 6.2 PARTIAL / 実験・提案

| 項目 | 内容 |
|---|---|
| J0 generic JSON → C0 crypto → COSM-LangP の汎用 orchestrator | 未実装（文書化済み） |
| PIG profile 1（CompressionStore/zstd artifact pack） | 未実装 |
| PHOTON/PROTON/ASM（`experiments/local-llm-photon-20261210/`） | 実験資産 |
| Manifest v2 | 意味定義を束ねる提案正本であり、既存 wire 仕様の version bump ではない |

### 6.3 NOT_RUN / 未成立

| 項目 | 内容 |
|---|---|
| 実 PHOTON Ghost 間の COSM-LangP 自律通信 | 未成立 |
| 未知 ID・世代不一致の READ/SYNC/repair 実 E2E | 未成立 |
| 3体安定常駐・監視・自動復旧の実機受入（TASK-A） | 未成立 |
| `UPDATE=0/9` のモデル境界を越えた自発的意味受理（TASK-B） | 未成立 |
| SIMD/HIP/Vulkan/GPGPU 共通演算核 | 保留 |

### 6.4 ロードマップ状況（`docs/cosm-lang/COSM-Lang-Implementation-Roadmap-v1.md`）

| ID | 内容 | 状況 |
|---|---|---|
| R0 | 名称・文書・責務整理 | 完了済み相当（commit `b86fdab` で `docs/cosm-lang/` 9文書を追加） |
| R1 | Phase0 / crypto / fragment reference | 成立 |
| R2 | semantic definitions + compact dictionary + Manifest v2 | 成立案 |
| R3 | PIG profile 0 common codec 接続 | 成立 |
| R4 | profile 1 PIG artifact pack | 未着手 |
| R5 | J0 / C0 outer preflight | 文書のみ |
| R6 | READ / SYNC / repair 実接続 | 未成立 |
| R7 | TASK-A runtime | 別案件 |
| R8 | TASK-B model boundary | 別案件 |
| R9 | common SIMD / GPU kernel | 保留 |

## 7. 注意点・確認されたギャップ・推奨の次アクション

### 確認できた注意点・整合ギャップ

- `main` が `origin/main` より 6 コミット先行（未プッシュ状態）
- `e9ce2b9` と `5217d9f` は同一メッセージ・同一 4 ファイル追加（+232行）の重複コミット
- `README.md` の License 欄が `(TODO: choose a license)` のまま（`LICENSE` は MITNC-1.0 に更新済み）
- `.codegraph/`、`AGENTS.md`、`docs/sessions/` が未追跡

### 推奨の次アクション

1. `README.md` の License 欄を `LICENSE`（MITNC-1.0）に合わせて更新する
2. 未追跡の `AGENTS.md` / `docs/sessions/` / `.codegraph/` の扱い（追跡対象・`.gitignore` 対象）を決める
3. 重複コミット `e9ce2b9` / `5217d9f` を含め、`origin/main` への push 前履歴整理要否を判断する
4. R4（PIG profile 1）・R5（J0/C0 outer preflight orchestrator）・R6（READ/SYNC/repair 実接続）の着手優先順を確定する
