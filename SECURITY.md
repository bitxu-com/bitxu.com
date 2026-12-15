# Política de Seguretat de Bitxu (`SECURITY.md`)

## Notificació de Vulnerabilitats

Si detectes una vulnerabilitat de seguretat a `bitxu.com`, **no obris un issue públic**. Envia un informe privat mitjançant **GitHub Security Advisories** a la pestanya *Security → Advisories* del repositori o contacta amb l'equip mantenidor a `security@bitxu.com`.

Inclou al teu informe:
- Component afectat (`bitxu-core`, `bitxu-paird`, `bitxu-ctl`, `bitxu-sync`, `bitxu-ai`, `bitxu-mod-*`, `os/` o `web/`).
- Passos reproduïbles o prova de concepte.
- Impacte potencial i versió / commit provat.

## Principis de Seguretat del Projecte

1. **Zero secrets al codi font:** totes les credencials, claus API, certificats privats i fitxers `.env` queden fora del control de versions. Els valors de desenvolupament local usen marcadors explícits (`change-me-*`).
2. **Aprovació explícita d'emparellament:** cap Node Apilable ni peer federat es pot unir al clúster sense token d'unió efímer ni aprovació explícita al Controlador, auditat amb cadena de hashes SHA-256 (`PairingAuditLog`).
3. **Zero-Knowledge Backup i 0-Retention LLM:** les còpies de seguretat remotes es xifren abans de sortir del dispositiu i els proveïdors d'IA s'ordenen prioritzant polítiques de retenció zero.
4. **Aïllament per namespaces i NetworkPolicy:** cada `Bitxu Module` es desplega dins el seu namespace `mod-<id>` amb polítiques de xarxa restrictives.
