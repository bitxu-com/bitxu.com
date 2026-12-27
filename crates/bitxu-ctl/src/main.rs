use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::sync::DeploymentProfile;
use bitxu_ctl::deployer::try_build_deployer_from_env;
use bitxu_ctl::identity::{build_identity_from_env, IdentityDirectory};
use bitxu_ctl::storage::{BitxuStore, PostgresIdentityDirectory};
use bitxu_ctl::{build_router, ControllerAppState};
use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

fn parse_profile_from_env() -> DeploymentProfile {
    match env::var("BITXU_PROFILE")
        .unwrap_or_else(|_| "home".into())
        .trim()
        .to_lowercase()
        .as_str()
    {
        "vps" => DeploymentProfile::Vps,
        "managed" => DeploymentProfile::Managed,
        _ => DeploymentProfile::Home,
    }
}

fn parse_arch_from_env() -> Arch {
    match env::var("BITXU_HOST_ARCH")
        .unwrap_or_else(|_| std::env::consts::ARCH.into())
        .trim()
        .to_lowercase()
        .as_str()
    {
        "x86_64" | "amd64" => Arch::Amd64,
        _ => Arch::Arm64,
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);
    let profile = parse_profile_from_env();
    let controller_id = env::var("BITXU_INSTANCE_ID")
        .or_else(|_| env::var("BITXU_CONTROLLER_ID"))
        .unwrap_or_else(|_| match profile {
            DeploymentProfile::Home => "bitxu-controller-01".into(),
            DeploymentProfile::Vps => "bitxu-vps-01".into(),
            DeploymentProfile::Managed => "bitxu-managed-01".into(),
        });
    let dns_domain = env::var("BITXU_DNS_DOMAIN").unwrap_or_else(|_| match profile {
        DeploymentProfile::Home => "bitxu.localhost".into(),
        DeploymentProfile::Vps => "bitxu.empresa.cat".into(),
        DeploymentProfile::Managed => "demo.is.bitxu.com".into(),
    });
    let hosts_file = env::var("BITXU_COREDNS_HOSTS_FILE")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);

    let deployer = match try_build_deployer_from_env() {
        Ok(d) => d,
        Err(err) => {
            tracing::error!(%err, "Error inicialitzant el backend de desplegament Kubernetes/Helm");
            std::process::exit(1);
        }
    };
    let db_url = env::var("BITXU_DATABASE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let state_dir = env::var("BITXU_STATE_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);
    let auth_required = env::var("BITXU_AUTH_REQUIRED")
        .ok()
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);

    let store: Option<Arc<BitxuStore>> = match db_url {
        Some(ref url) => match BitxuStore::connect_postgres(url, state_dir.as_deref()).await {
            Ok(s) => Some(Arc::new(s)),
            Err(err) => {
                tracing::error!(%err, "Error connectant amb PostgreSQL central BitxuStore");
                std::process::exit(1);
            }
        },
        None => None,
    };

    let identity: Arc<dyn IdentityDirectory> = if env::var("BITXU_LLDAP_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .is_some()
    {
        build_identity_from_env()
    } else if let Some(ref st) = store {
        match PostgresIdentityDirectory::new(st.clone()).await {
            Ok(dir) => Arc::new(dir),
            Err(err) => {
                tracing::error!(%err, "Error inicialitzant directori d'identitat PostgreSQL");
                std::process::exit(1);
            }
        }
    } else {
        build_identity_from_env()
    };

    let deploy_backend = deployer.backend_name();
    let identity_backend = identity.backend_name();
    let mut state = ControllerAppState::with_profile(
        controller_id.clone(),
        profile,
        dns_domain.clone(),
        hosts_file,
        deployer,
        identity,
    )
    .with_auth_required(auth_required);

    if let Some(ref dir) = state_dir {
        state = state.with_state_dir(dir.clone()).await;
    }

    if let Some(st) = store {
        state = match state.with_store(st).await {
            Ok(s) => s,
            Err(err) => {
                tracing::error!(%err, "Error restaurant estat des de PostgreSQL");
                std::process::exit(1);
            }
        };
    }

    // Si el controlador arrenca amb NVIDIA BOLT incrustat (`BITXU_BOLT_ENDPOINT`), el registrem com a proveïdor LLM per defecte sense trepitjar claus existents.
    state.ai.gateway.seed_bolt_from_env().await;

    if matches!(profile, DeploymentProfile::Vps | DeploymentProfile::Managed) {
        let cpu_cores: f64 = env::var("BITXU_HOST_CPU")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(4.0);
        let ram_mb: u64 = env::var("BITXU_HOST_RAM_MB")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8192);
        let disk_gb: f64 = env::var("BITXU_HOST_DISK_GB")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(160.0);
        state
            .register_vps_host(NodeInventory {
                node_id: controller_id,
                hostname: dns_domain,
                role: NodeRole::Controller,
                arch: parse_arch_from_env(),
                cpu_cores,
                ram_mb,
                disk_gb,
                accelerators: vec![],
            })
            .await;
    }

    let addr = format!("0.0.0.0:{port}");
    if let Ok(pass) = env::var("BITXU_BACKUP_PASSPHRASE") {
        if !pass.trim().is_empty() && state.store.is_some() {
            let hours: u64 = env::var("BITXU_BACKUP_INTERVAL_HOURS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(24);
            let bk_state = state.clone();
            tokio::spawn(async move {
                let mut tick = tokio::time::interval(std::time::Duration::from_secs(hours.max(1) * 3600));
                loop {
                    tick.tick().await;
                    bk_state.persist_to_store().await;
                    if let Some(store) = bk_state.store.clone() {
                        match bk_state.backups.create(&store, &pass, &bk_state.http_client).await {
                            Ok(r) => tracing::info!(backup_id = %r.backup_id, offsite = ?r.offsite_uploaded, "Backup programat creat"),
                            Err(err) => tracing::error!(%err, "Backup programat fallit"),
                        }
                    }
                    for pol in bk_state.backups.due_policies().await {
                        match bitxu_ctl::run_module_backup_internal(&bk_state, &pol.module_id, &pass).await {
                            Ok(r) => tracing::info!(module_id = %r.module_id, target_id = %r.target_id, key = %r.object_key, "Backup programat d'app completat"),
                            Err(err) => tracing::error!(module_id = %pol.module_id, %err, "Backup programat d'app fallit"),
                        }
                    }
                    bk_state.persist_to_store().await;
                }
            });
        }
    }
    let sched_state = state.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            tick.tick().await;
            for rule in sched_state.agent_infra.due_schedule_triggers().await {
                if let Err(err) = bitxu_ctl::agent_infra::fire_trigger_internal(
                    &sched_state,
                    &rule.id,
                    &format!("schedule:{}", rule.id),
                )
                .await
                {
                    tracing::warn!(trigger_id = %rule.id, %err, "Trigger programat fallit");
                }
            }
        }
    });
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("No s'ha pogut obrir el port de bitxu-ctl");
    tracing::info!(
        profile = %profile.as_str(),
        %deploy_backend,
        %identity_backend,
        ui = %format!("http://127.0.0.1:{port}"),
        "bitxu-ctl escoltant a {addr}"
    );
    axum::serve(listener, build_router(state))
        .await
        .expect("Error executant bitxu-ctl");
}
