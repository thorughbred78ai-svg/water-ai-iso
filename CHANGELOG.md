# Changelog

All notable changes to water-ai-iso are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]
- 專案名稱最前面新增「台灣」前綴（頁首與專案介紹同步）。
- tw-wastewater-mass-balance-mit v0.1.0: plant-wide per-unit mass balance (BOD/COD/SS/TN/NH3-N/TP), effluent vs user limits, oxygen/energy/carbon/sludge, DO/SRT/anoxic optimizer; BSM1/BSM2-concept benchmark validation (synthetic/analytic, real-plant accuracy cannot_judge). 2026-12-31.
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased

## [0.1.1](https://github.com/thorughbred78ai-svg/water-ai-iso/compare/v0.1.0...v0.1.1) - 2026-12-31

### Added

- Taiwan wastewater mass-balance MIT model tw-wastewater-mass-balance-mit v0.1.0 (benchmark validated)
- flagship-parity revamp (Primer/Linear day-night theme, i18n6 partial, local AI status gate, evidence labelling)

### Fixed

- six-language UI switching (hh-i18n-v2)
- dark mode text/background contrast (hh-dark-fix-v2)
- remove bureau/city header branding, retake screenshot

### Other

- prefix project name with Taiwan (name, header, description)
- remove Taoyuan City / Water Resources Bureau wording from names and READMEs
- hh-spec-v5 personal-data + VPN access (hh-pii-v1/hh-vpn-v1)
- adopt hh-spec-v3 verification gate and qwen3.5:0.8b default
- adopt hh-spec-v2 unified spec (international standards, deploy check)
- add offline behaviour section
- AI handoff/governance batch (AGENTS, llms.txt, templates, Scorecard/SBOM)
- adopt taiwan-shared-crates service-core v0.1.0
- disable Renovate, keep Dependabot
- add Renovate, justfile, typos/taplo lint CI
- add Dependabot, CI matrix, cargo audit and release-plz (publish=false)
- add Dependabot, CI matrix, cargo audit and release-plz (publish=false)
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
