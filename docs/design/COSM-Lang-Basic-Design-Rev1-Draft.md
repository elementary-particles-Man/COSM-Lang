# COSM-Lang 基本設計書

- 文書ID: `COSM-LANG-BD`
- 版: `Rev.1 Draft`
- 状態: 承認前・Draft
- 作成日: 2026-12-26
- 位置付け: `Rev.0 Draft`（2026-12-16）の改訂ドラフト。`COSM-LANG-P0-DESIGN-AUDIT-001`（2026-12-22）と `P0-03 MLA現行実装監査`（`MemLib2AI` HEAD `900fa83`）の確定事実を反映する。ADMIN承認前であり、正式正本ではない。

## 1. 最上位目的

- AIの自由な言語活動を可能とする。
- 無益な会話の自由を保障する。
- 効率化の対象は物理コストのみとする。
- 言語に最終完成はない。

上記は `Rev.0 Draft` から完全継承し、縮小しない。

## 2. 主要改訂点

| # | 項目 | Rev.1 Draft の確定内容 |
|---|---|---|
| 1 | リポジトリ実体 | 実体名: `/mnt/thpdoc/Develop/COSM-Lang`。GitHub: `elementary-particles-Man/COSM-Lang`、ID `1002624548` / `R_kgDOO8LWJA`。実装配置: `src/cosm_langp/` ＋互換 `src/thp_tcp_translator/` |
| 2 | 二層分離 | 輸送・暗号カーネル（既存Phase0/CBOR/AES-GCM/fixed token）と、言語不変カーネル（境界・階層・引用・エスケープ・未知要素・過去定義復元）を分離する |
| 3 | 空間分離 | 1 byte opcode（1..19）および context token（128..255）は通信制御空間であり、WORD意味空間の上限ではない |
| 4 | ゲート適用境界 | `v1.0.3` の `LIVE_ACCEPTED` ゲートは Strict Transport/Task Profile に限定する。Open Discourse Profile（提案）とは適用境界を分離する |
| 5 | MLA | `MemLib2AI`（`memlib2ai-core`）の実体・不変revisionモデル・Tombstone・`R0..R3/RAW`・`src/thp_dict_pack.rs`存在を反映する。PIG依存（`pageindex2gpt-core` rev `fdaa073`）の機械的置換は禁止し、MLA非接続での単体成立を明記する |
| 6 | 参照基準 | CI: `.github/workflows/ci.yml`、`Cargo.lock`追跡、Run `50911274094` success。`Manifest v2` 15/15 PASS を参照基準とする |
| 7 | 未解決維持 | 論理表現4候補、NSM 65、物理表現ASCII/Pixel/u23/Zstd/QOI、性別属性、疑似感情・疑似人格、`SILENCE_ACT`表現、`UPDATE=0/9`モデル境界原因、SSSOM/Cambria/Subjective Logic/Belnap四値論理は保留維持 |

## 3. 承認待ち項目

- 本 `Rev.1 Draft` の ADMIN承認
- Open Discourse Profile の適用境界の確定
- 未解決・判断保留項目の各判断

## 4. 次工程

1. `Rev.1` 正式承認
2. P2総合詳細設計書
3. P3言語カーネル実装
