---
status: accepted
date: 2026-12-28
---

# ADR-0014: Facturació Stripe Rellotge Suís (Dia 25 / Gràcia 5 Dies / Risc Zero) i Revenda 1:1 d'Hetzner Storage Box (5 / 10 / 20 TB) Només per a Backups

Aquesta decisió refina i concreta l'[ADR-0010](./0010-s3-backup-targets-quotas-and-rack-s3.md) per alinear el model econòmic i tècnic del servei de pagament [`bitxu-backup-service`](https://github.com/bitxu-com/bitxu-backup-service) amb tres invariants estrictes de **risc zero**:

## Decisions d'Arquitectura

1. **Separació estricta `backup_only` (zero caiguda d'apps):**
   - El servei extern `BitxuManagedS3` (Hetzner Storage Box exposada via capa S3 amb xifrat client-side Zero-Knowledge) s'utilitza **exclusivament** per a còpies de seguretat externes (`service_role = "backup_only"`).
   - `storage_resolver.rs` impedeix muntar `BitxuManagedS3` com a emmagatzematge primari POSIX de cap aplicació.
   - Si una subscripció caduca o es cancel·la, les apps i dades locals de la persona segueixen **100% operatives**; únicament s'aturen les pujades de backups externs (`402 Payment Required`).

2. **Oferta 1:1 exacta d'Hetzner Storage Box (5 / 10 / 20 TB, sense paquets inventats):**
   - Els únics plans de pagament són les tres Storage Boxes d'Hetzner amb aprovisionament automàtic per API (`https://api.hetzner.com/v1/storage_boxes`):
     - `tier-5tb` (**BX21**, 5 TiB, **24,00 €/mes**, cost Hetzner 10,90 € s/IVA, fins a 20 snapshots).
     - `tier-10tb` (**BX31**, 10 TiB, **45,00 €/mes**, cost Hetzner 20,80 € s/IVA, fins a 30 snapshots).
     - `tier-20tb` (**BX41**, 20 TiB, **89,00 €/mes**, cost Hetzner 40,60 € s/IVA, fins a 40 snapshots).
   - `tier-free` (2 GiB locals de prova al servidor Bitxu, sense targeta i sense caixa Hetzner) es manté només per provar l'ecosistema.
   - S'eliminen `tier-1tb` (`bx11`), `tier-66tb` (`sx65`), `tier-154tb` (`sx135`), `tier-enterprise` i el complement fictici de node d'equip de 20 €/mes per a 6+ usuaris.
   - Només s'ofereix i es consulta el que l'API oficial d'Hetzner suporta realment: ubicacions UE `fsn1` (Falkenstein, DE) i `hel1` (Helsinki, FI), fins a 100 subcomptes i 10 connexions simultànies, trànsit il·limitat (fair use), snapshots manuals/automàtics (20/30/40) i protecció RAID local amb checksums en **un únic host UE (no georeplicat)**.

3. **Rellotge suís econòmic amb Stripe (`bitxu-backup-service`):**
   - **Pay-First:** No s'ordena cap Storage Box a Hetzner fins que arriba un webhook Stripe signat (amb protecció anti-replay `tolerance = 300s` i deduplicació per `event.id`) confirmant pagament (`checkout.session.completed` amb `payment_status = "paid"` o `invoice.paid`).
   - **Cobrament anticipat el dia 25 (`pre_billing_lead_days = 5`):** Les subscripcions es creen amb `billing_cycle_anchor` al dia 25 del mes (`09:00:00Z`), cobrant 5 dies abans del venciment mensual.
   - **Període de gràcia de 5 dies i baixa automàtica de risc zero:**
     - En `invoice.payment_failed`, l'estat passa a `past_due_grace` amb `grace_deadline_at = min(now + 5d, provider_renewal_at)` i s'emet l'avís `payment_failed_day0`.
     - El procés en segon pla (`run_zero_risk_sweep`, cada 5 minuts) envia recordatori el dia 2 (`grace_reminder_day2`) i avís crític les últimes 24 hores (`grace_final_24h_day4`).
     - Si `invoice.paid` arriba abans del límit, la subscripció es recupera sense interrupció.
     - Si venç el termini sense pagament (o en `customer.subscription.deleted` / `invoice.marked_uncollectible`), es cancel·la la subscripció a Stripe, s'executa `DELETE /v1/storage_boxes/{id}` a Hetzner (`BITXU_HETZNER_AUTO_DELETE_ON_CANCEL=true` per defecte), amb reintent persistent en estat `deprovisioning` si Hetzner retorna un error transitori, i es bloqueja S3 amb `402 Payment Required`.
   - **Autogestió integrada i factures PDF:** La plataforma (`bitxu.com` i `bitxu-ctl`) integra Stripe Billing Portal (`POST /api/billing/portal`), canvi de pla (`change-plan`), cancel·lació, consulta de factures i descàrrega directa de factures en PDF (`GET /api/billing/invoices/{id}/pdf`).
