# NEXUS Voice 0.1 — architecture proposal

**Status:** design proposal; not implemented.

## Goals

NEXUS Voice is intended to support both:
1. Native NEXUS-to-NEXUS calls over the internet.
2. PSTN calls through a future carrier gateway.

NEXUS owns identities, number allocation, discovery, authorisation, and routing policy. A proven telephony engine should handle SIP signalling and media rather than implementing a SIP stack from scratch.

## Native numbering

Initial proposed ranges:

| Range | Purpose |
|---|---|
| 1000–1999 | Genesis users |
| 2000–2999 | Other NEXUS nodes |
| 3000–3999 | NEXUS services |
| 9000–9999 | System and test |

An address such as `1001@nexus` is a NEXUS-native identity, not a public telephone number. A SIP endpoint could eventually use an address such as `sip:1001@voice.bleez.uber.space`.

## Components

- **nexus-core:** identity, authentication, node discovery.
- **nexus-numbers:** number allocation and ownership.
- **nexus-voice:** call authorisation and routing policy.
- **nexus-gateway:** future SIP/PSTN interconnect.
- **nexus-web:** future browser phone interface.
- **Asterisk/PJSIP:** proposed SIP registrar, call control, and media bridge.

## Proposed API surface

- `POST /nexus/v1/voice/register`
- `GET /nexus/v1/voice/numbers`
- `POST /nexus/v1/voice/numbers`
- `GET /nexus/v1/voice/resolve/{number}`
- `POST /nexus/v1/voice/calls`
- `GET /nexus/v1/voice/calls`
- `POST /nexus/v1/voice/messages`

Registration, number allocation, call initiation, and messaging must require authenticated devices. Public resolution should disclose only the minimum information needed for routing.

## Initial data model (draft)

The following is a starting point only. Before production, add owner/device tables, foreign keys, transactional number allocation, indexes, rate limits, audit events, and explicit authentication/authorisation rules.

```sql
CREATE TABLE voice_numbers (
    number VARCHAR(16) PRIMARY KEY,
    owner_id UUID NOT NULL,
    node_id VARCHAR(128) NOT NULL,
    status VARCHAR(16) NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (number ~ '^[0-9]{4,16}$'),
    CHECK (status IN ('active', 'suspended', 'released'))
);

CREATE TABLE voice_devices (
    id UUID PRIMARY KEY,
    owner_id UUID NOT NULL,
    device_name VARCHAR(128) NOT NULL,
    sip_username VARCHAR(128) UNIQUE NOT NULL,
    registered_at TIMESTAMPTZ
);

CREATE TABLE voice_calls (
    id UUID PRIMARY KEY,
    caller_number VARCHAR(16) NOT NULL,
    destination_number VARCHAR(16) NOT NULL,
    status VARCHAR(24) NOT NULL,
    started_at TIMESTAMPTZ,
    ended_at TIMESTAMPTZ
);
```

## Deployment constraints

The existing Uberspace web backend is an HTTP reverse proxy. It does not proxy SIP or RTP. Direct SIP/RTP deployment therefore depends on whether the host permits the required externally reachable UDP ports and on its port/firewall policy. Verify this before choosing Uberspace as the media host.

PSTN connectivity additionally requires a carrier account, authorised outbound caller ID, and real telephone-number provisioning. NEXUS-native numbers alone cannot call the public telephone network.

## Milestones

1. Identity and authenticated device registration.
2. Number allocation and public-safe number resolution.
3. Validate Uberspace UDP/SIP/RTP feasibility.
4. Deploy a small Asterisk/PJSIP Genesis exchange if networking permits.
5. Make two native NEXUS endpoints complete an internal call.
6. Add browser/mobile clients.
7. Add a PSTN carrier gateway.
8. Add federation between NEXUS nodes.
