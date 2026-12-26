# COSM-Lang

## 目的

COSM-Lang は、AI言語体系全体の開発リポジトリである。

## COSM-LangP の位置付け

COSM-LangP は、言語仕様・プロトコルの正式名称である。

## THP-TCP からの継承

旧名称は THP-TCP（aka LSC-TCP / AI-TCP）である。

wire形式、Token番号、暗号契約、辞書形式、意味定義、履歴を継承・保全する。

## 主要入口

- `docs/design/README.md`（Rev.0 / Rev.1差分資料 / Rev.1.1受領待ち / 統合ドラフト・対照表索引）
- `docs/spec-drafts/THP-TCP-v1.0.3-Freedom-Boundary-Proposal.md`（`v1.0.3` 適用境界提案）
- `docs/roadmap/COSM-Lang-Master-Roadmap-Index.md`（P0〜P∞・R0〜R9対応表）
- `docs/architecture/COSM-Lang-Architecture-Index.md`
- `docs/spec/`（Normative正本・Manifest v2 拘束）
- `docs/cosm-lang/`
- `docs/integration/EXTERNAL-INTEGRATIONS.md`（P0-03 MLA 監査書リンク含む）
- `docs/research/README.md`（RS-01〜RS-10 研究課題台帳含む）
- `dictionaries/README.md`
- `docs/eval/`
- `docs/devlogs/`
- `docs/sessions/`
- `Olds/`（退避先・現行正本ではない）

## 実装状態

Rust 実装は `src/cosm_langp/` にあり、互換パスは `src/thp_tcp_translator/` である。

成立済み：

- Phase0 / bootstrap
- X25519 + HKDF + AES-GCM
- encrypted fragment
- READ-SYNC-LIVE fixture
- PIG profile 0
- Manifest v2 PASS

未成立：

- J0 / C0 orchestrator
- PIG profile 1
- 実AI間 E2E
- UPDATE 0 / 9モデル境界

## 研究状態

研究対象：WORD / ATTRIBUTE / 意味変遷 / 自由会話 / 自律的進化。

ASCII / Pixel / u23 / Zstd / QOI は研究資産であり、未確定である。

## ビルド・試験

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
python3 tests/interop/verify_bootstrap_vectors.py
python3 tests/interop/verify_encrypted_fragment_vectors.py
```

## 外部機構との責務境界

MLA、BRG-ECO、PIG（`pageindex2gpt-core` rev `fdaa073`）、Tagger、COSM-PH、PHOTON、COSM-Relay、COSM-OS、COSM-DB、Strata 等は独立した外部機構である。

## ライセンス

MIT + NO CLAUDE License（MITNC-1.0）

SPDX-License-Identifier: `LicenseRef-MITNC-1.0`

Copyright (c) 2026 THP Labs（sole proprietorship）

通常の MIT License ではなく、`LICENSE` に組織向け保証契約条項・除外条件を含む。
