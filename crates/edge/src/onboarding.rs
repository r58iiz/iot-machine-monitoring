use anyhow::Context;
use rcgen::{CertificateParams, DistinguishedName, DnType, IsCa, KeyPair};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fs;

use crate::config::{EdgeConfig, get_config_dir, save_config};

#[derive(Serialize)]
struct ClaimEdgeRequest {
    pin_code: String,
    csr: String,
    edge_name: String,
}

#[derive(Deserialize)]
struct ClaimEdgeResponse {
    edge_id: i64,
    tenant_id: i64,
    broker_url: String,
    status: String,
    edge_crt: String,
    ca_crt: String,
}

pub async fn onboard(backend_url: &str, pin: &str, edge_name: &str) -> anyhow::Result<()> {
    println!("Starting onboarding process for '{}'...", edge_name);

    // 1. Generate RSA Key Pair and CSR
    let key_pair = KeyPair::generate()?;
    let private_key_pem = key_pair.serialize_pem();

    let mut params = CertificateParams::new(vec![edge_name.to_string()])?;
    params.distinguished_name = DistinguishedName::new();
    params
        .distinguished_name
        .push(DnType::CommonName, edge_name);
    params.is_ca = IsCa::NoCa;

    let csr = params.serialize_request(&key_pair)?;
    let csr_pem = csr.pem()?;

    // 2. Call backend
    let client = Client::new();
    let url = format!("{}/edges/claim", backend_url);

    let req_body = ClaimEdgeRequest {
        pin_code: pin.to_string(),
        csr: csr_pem,
        edge_name: edge_name.to_string(),
    };

    println!("Sending CSR to backend {}", url);
    let resp = client.post(&url).json(&req_body).send().await?;

    if !resp.status().is_success() {
        let err_text = resp.text().await?;
        anyhow::bail!("Failed to claim edge: {}", err_text);
    }

    let claim_resp: ClaimEdgeResponse = resp.json().await?;

    println!(
        "Successfully claimed! Edge ID: {}, Tenant ID: {}",
        claim_resp.edge_id, claim_resp.tenant_id
    );

    // 3. Save certificates
    let config_dir = get_config_dir()?;
    let certs_dir = config_dir.join("certs");
    if !certs_dir.exists() {
        fs::create_dir_all(&certs_dir)?;
    }

    fs::write(certs_dir.join("private.key"), private_key_pem)
        .context("Failed to write private key")?;
    fs::write(certs_dir.join("edge.crt"), claim_resp.edge_crt)
        .context("Failed to write edge cert")?;
    fs::write(certs_dir.join("ca.crt"), claim_resp.ca_crt).context("Failed to write ca cert")?;

    // 4. Save config
    let config = EdgeConfig {
        tenant_id: claim_resp.tenant_id,
        edge_id: claim_resp.edge_id,
        broker_url: claim_resp.broker_url,
    };

    save_config(&config)?;

    println!(
        "Onboarding complete! Config and certificates saved to {:?}",
        config_dir
    );
    Ok(())
}
