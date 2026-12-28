# fs-connection-contract

The platform-free contract of the connections to outside services (`fs-connection-*`): the checked values (`ServiceKind`, `WayName`, `AccountId`, `LeaseRef`, `ServiceEndpoint`), the `Connection` trait whose every method answers `Unsupported` unless a kind overrides it, and the `EgressDoor` a kind sends through. A kind gets a door minted for one caller and one account; the door reads the stored endpoint and credential reference at call time. No method takes or returns a secret.

Status: 0.1.0, first head, only lightly tested.
