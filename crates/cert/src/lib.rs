use openssl::asn1::Asn1Time;
use openssl::bn::BigNum;
use openssl::hash::MessageDigest;
use openssl::nid::Nid;
use openssl::pkey::PKey;
use openssl::x509::{X509, X509Builder, X509NameBuilder, X509Req};
use std::error::Error;

pub struct CaCredentials {
    pub ca_cert_pem: String,
    pub ca_key_pem: String,
}

pub fn sign_csr(
    csr_pem: &str,
    ca_creds: &CaCredentials,
    tenant_id: i64,
    edge_id: i64,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    // Parse CA cert and key
    let ca_cert = X509::from_pem(ca_creds.ca_cert_pem.as_bytes())?;
    let ca_key = PKey::private_key_from_pem(ca_creds.ca_key_pem.as_bytes())?;

    // Parse CSR
    let req = X509Req::from_pem(csr_pem.as_bytes())?;

    // Build certificate
    let mut builder = X509Builder::new()?;
    builder.set_version(2)?;

    // Serial number
    let mut serial = BigNum::new()?;
    serial.rand(128, openssl::bn::MsbOption::MAYBE_ZERO, false)?;
    let asn1_serial = serial.to_asn1_integer()?;
    builder.set_serial_number(&asn1_serial)?;

    // Validity
    let not_before = Asn1Time::days_from_now(0)?;
    let not_after = Asn1Time::days_from_now(365)?;
    builder.set_not_before(&not_before)?;
    builder.set_not_after(&not_after)?;

    // Subject and public key from CSR
    // Set Common Name to `edge:{tenant_id}:{edge_id}` for broker ACLs
    let mut name_builder = X509NameBuilder::new()?;
    name_builder.append_entry_by_nid(Nid::COMMONNAME, &format!("{}/{}", tenant_id, edge_id))?;
    let subject_name = name_builder.build();
    builder.set_subject_name(&subject_name)?;
    let pubkey = req.public_key()?;
    builder.set_pubkey(&pubkey)?;

    // Issuer from CA
    builder.set_issuer_name(ca_cert.subject_name())?;

    // Sign
    builder.sign(&ca_key, MessageDigest::sha256())?;

    let cert = builder.build();
    let pem = cert.to_pem()?;
    Ok(String::from_utf8(pem)?)
}
