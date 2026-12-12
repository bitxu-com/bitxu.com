# Bitxu Mobile App (`apps/mobile`)

Aplicació mòbil i web (React Native + Expo + TypeScript) per inicialitzar i gestionar el teu servidor **Bitxu**.

## Flux d'Onboarding Intel·ligent

1. **Detecció Wi-Fi automàtica en obrir l'app:** comprova si ja hi ha un controlador Bitxu operatiu a la xarxa Wi-Fi actual (`/api/setup/status`).
2. **Fallback immediat a Bluetooth (BLE):** si no troba cap servidor a la Wi-Fi, cerca automàticament controladors en mode inicialització (`UNPROVISIONED_BLE`).
3. **Board d'inicialització Wi-Fi:** proposa la **Wi-Fi connectada actualment al mòbil** (amb un toc) + contrasenya, i genera automàticament en segon pla un `claim_token` efímer, fus horari i idioma.
4. **Espera guiada i recuperació d'errors:** es manté a la pantalla d'espera fins que el servidor confirma per Bluetooth, reinicia i apareix a la Wi-Fi. Si falla la clau o el servidor no arriba a la Wi-Fi, torna a la primera pantalla mostrant l'error clarament.
5. **Configuració estàndard post-Wi-Fi:** un cop confirmat a la Wi-Fi, demana el nom del servidor, domini intern i compte administrador, i dona accés complet al tauler (Resum, Nodes, Usuaris, Sobirania/DNS/Auditoria).

## Provar-ho ara en local amb el Simulador

Terminal 1 (Controlador sense Wi-Fi inicial → BLE → Wi-Fi online):

```bash
cargo run -p bitxu-sim -- --onboarding-demo --ctl-port 18082 --ble-port 18097
```

Terminal 2 (App Bitxu en navegador Web o mòbil via Expo):

```bash
cd apps/mobile
npm install
npm run web
```

> **Consell per provar errors:** introdueix `WRONG_PASSWORD` com a contrasenya Wi-Fi per verificar com l'app detecta l'error i torna a la primera pantalla amb el missatge d'error. Després prova una contrasenya vàlida (≥ 4 caràcters) per completar tot el flux fins al tauler!

## Tests i Build Web

```bash
cd apps/mobile
npm run typecheck
npm test
npm run build:web
```
