//! The client configuration's refusals, each on the input that earns it —
//! the happy path is exercised end-to-end by the transport tests.

use super::client_config;
use crate::test_support::serve::config_with;
use crate::test_support::{material, mint_ca, mint_leaf, scratch};
use rustls::NamedGroup;
use rustls::crypto::aws_lc_rs::{default_provider, kx_group};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};

/// One mTLS handshake, in memory (a flight is read to its end: one read takes
/// 4 KiB of it, and an ML-DSA-87 chain is longer), between this seat's own configuration and
/// a server whose provider is `peer`: the key exchange group the two agreed.
fn agreed(peer: CryptoProvider) -> NamedGroup {
    let dir = scratch();
    mint_ca(&dir, "ca");
    mint_leaf(&dir, "ca", "server", true);
    mint_leaf(&dir, "ca", "client", false);
    let seat = client_config(&material(&dir, "ca", "client", "127.0.0.1:1")).unwrap();
    let name = rustls::pki_types::ServerName::try_from("127.0.0.1").unwrap();
    let mut client = rustls::ClientConnection::new(seat, name).unwrap();
    let mut server =
        rustls::ServerConnection::new(config_with(&dir, "ca", "server", peer)).unwrap();
    while client.is_handshaking() || server.is_handshaking() {
        let mut flight = Vec::new();
        client.write_tls(&mut flight).unwrap();
        let mut unread = flight.as_slice();
        while !unread.is_empty() {
            server.read_tls(&mut unread).unwrap();
            server.process_new_packets().unwrap();
        }
        let mut flight = Vec::new();
        server.write_tls(&mut flight).unwrap();
        let mut unread = flight.as_slice();
        while !unread.is_empty() {
            client.read_tls(&mut unread).unwrap();
            client.process_new_packets().unwrap();
        }
    }
    client.negotiated_key_exchange_group().unwrap().name()
}

fn offering(groups: Vec<&'static dyn SupportedKxGroup>) -> CryptoProvider {
    CryptoProvider {
        kx_groups: groups,
        ..default_provider()
    }
}

/// **The property the provider was changed for** (bl-12b7): a peer that will
/// speak nothing but the hybrid group is reached, so this seat OFFERS it.
#[test]
fn a_peer_offering_only_the_hybrid_group_is_reached() {
    let group = agreed(offering(vec![kx_group::X25519MLKEM768]));
    assert_eq!(group, NamedGroup::X25519MLKEM768);
}

/// The other order of the rollout: a server that has not moved offers no
/// post-quantum group at all, and the handshake still lands.
#[test]
fn a_peer_offering_only_x25519_is_still_reached() {
    let group = agreed(offering(vec![kx_group::X25519]));
    assert_eq!(group, NamedGroup::X25519);
}

/// Offered is not preferred. A peer holding both groups — classical FIRST in
/// its own list — still lands on the hybrid, because this seat lists it first
/// and a rustls server (which the yog server is) picks in the client's order.
#[test]
fn a_peer_holding_both_lands_on_the_hybrid_group() {
    let both = offering(vec![kx_group::X25519, kx_group::X25519MLKEM768]);
    assert_eq!(agreed(both), NamedGroup::X25519MLKEM768);
}

#[test]
fn a_provisioned_store_builds() {
    let dir = scratch();
    mint_ca(&dir, "ca");
    mint_leaf(&dir, "ca", "client", false);
    let m = material(&dir, "ca", "client", "127.0.0.1:1");
    client_config(&m).unwrap();
}

#[test]
fn a_missing_chain_refuses_by_path() {
    let dir = scratch();
    mint_ca(&dir, "ca");
    mint_leaf(&dir, "ca", "client", false);
    let mut m = material(&dir, "ca", "client", "127.0.0.1:1");
    m.chain = dir.join("gone.pem");
    assert!(client_config(&m).unwrap_err().contains("gone.pem"));
}

#[test]
fn a_missing_key_refuses_by_path() {
    let dir = scratch();
    mint_ca(&dir, "ca");
    mint_leaf(&dir, "ca", "client", false);
    let mut m = material(&dir, "ca", "client", "127.0.0.1:1");
    m.key = dir.join("gone.key");
    assert!(client_config(&m).unwrap_err().contains("gone.key"));
}

#[test]
fn an_empty_chain_file_is_no_certificate() {
    let dir = scratch();
    mint_ca(&dir, "ca");
    mint_leaf(&dir, "ca", "client", false);
    std::fs::write(dir.join("empty.pem"), "").unwrap();
    let mut m = material(&dir, "ca", "client", "127.0.0.1:1");
    m.chain = dir.join("empty.pem");
    assert!(client_config(&m).unwrap_err().contains("no certificate"));
}

#[test]
fn an_empty_anchor_file_is_no_certificate() {
    let dir = scratch();
    mint_ca(&dir, "ca");
    mint_leaf(&dir, "ca", "client", false);
    std::fs::write(dir.join("empty-ca.pem"), "").unwrap();
    let mut m = material(&dir, "ca", "client", "127.0.0.1:1");
    m.anchors = dir.join("empty-ca.pem");
    assert!(client_config(&m).unwrap_err().contains("no certificate"));
}

#[test]
fn a_garbage_anchor_refuses() {
    let dir = scratch();
    mint_ca(&dir, "ca");
    mint_leaf(&dir, "ca", "client", false);
    // A well-formed PEM block whose DER is nonsense: the pem iterator hands
    // it over and the trust-store add is what refuses it.
    std::fs::write(
        dir.join("junk.pem"),
        "-----BEGIN CERTIFICATE-----\nbm90cmVhbCBqdW5rIGRlcg==\n-----END CERTIFICATE-----\n",
    )
    .unwrap();
    let mut m = material(&dir, "ca", "client", "127.0.0.1:1");
    m.anchors = dir.join("junk.pem");
    assert!(client_config(&m).unwrap_err().contains("junk.pem"));
}

#[test]
fn a_key_that_does_not_match_the_chain_refuses_as_identity() {
    let dir = scratch();
    mint_ca(&dir, "ca");
    mint_leaf(&dir, "ca", "client", false);
    mint_leaf(&dir, "ca", "other", false);
    let mut m = material(&dir, "ca", "client", "127.0.0.1:1");
    m.key = dir.join("other.key");
    assert!(client_config(&m).unwrap_err().contains("client identity"));
}
