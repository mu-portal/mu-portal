// The scope that each service of the API needs. The scope "owner" is in "play", and "play" is
// in "read". Cedar refuses each call that no rule permits.
//
// Write no `forbid` here: Cedar skips a rule whose evaluation fails, and a skipped `forbid`
// opens the call.

@id("read")
permit (
  principal in Scope::"read",
  action == Action::"mu.v1.ViewService",
  resource
);

@id("play")
permit (
  principal in Scope::"play",
  action in [Action::"mu.v1.PlayService", Action::"mu.v1.LayoutService"],
  resource
);

@id("owner")
permit (
  principal in Scope::"owner",
  action in [
    Action::"mu.v1.WorldService",
    Action::"mu.v1.SecretService",
    Action::"mu.v1.ServerService"
  ],
  resource
);

// Only the host manages the devices, so no device can pair or remove another one.
@id("host")
permit (
  principal in Scope::"owner",
  action == Action::"mu.v1.DeviceService",
  resource
) when {
  principal.listener == "unix"
};
