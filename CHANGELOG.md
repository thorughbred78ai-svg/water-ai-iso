# Changelog

All notable changes to water-ai-iso are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]
- 專案名稱最前面新增「台灣」前綴（頁首與專案介紹同步）。
- tw-wastewater-mass-balance-mit v0.1.0: plant-wide per-unit mass balance (BOD/COD/SS/TN/NH3-N/TP), effluent vs user limits, oxygen/energy/carbon/sludge, DO/SRT/anoxic optimizer; BSM1/BSM2-concept benchmark validation (synthetic/analytic, real-plant accuracy cannot_judge). 2026-12-31.
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
