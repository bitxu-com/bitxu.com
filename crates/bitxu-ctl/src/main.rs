use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::sync::DeploymentProfile;
use bitxu_ctl::deployer::try_build_deployer_from_env;
use bitxu_ctl::identity::build_identity_from_env;
use bitxu_ctl::{build_router, ControllerAppState};
use std::env;
use std::path::PathBuf;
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
    let identity = build_identity_from_env();
    let deploy_backend = deployer.backend_name();
    let identity_backend = identity.backend_name();
    let state = ControllerAppState::with_profile(
        controller_id.clone(),
        profile,
        dns_domain.clone(),
        hosts_file,
        deployer,
        identity,
    );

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
