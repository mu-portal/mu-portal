//! The name of a surface as a person types it: `<surface>` for a surface of the device of the
//! caller, or `<device>#<surface>`.

use mu_client::{ConfigScope, DeviceId, NO_ID, PortalClient, SurfaceId, SurfaceKey};
use mu_config::{Kind, Os};
use mu_proto as proto;

use crate::bootstrap::Server;
use crate::client::answered;

/// The full name of `surface`: `<device>#<surface>`.
pub(crate) fn full(surface: &proto::Surface) -> String {
    format!("{}#{}", surface.device, surface.name)
}

/// The error for `typed`, a name that no surface has.
pub(crate) fn unknown(typed: &str) -> String {
    format!("{typed}: no surface has this name")
}

/// The surface of `server` that `typed` names, and its ids, for a verb of a device with the scope
/// `read`.
///
/// # Errors
///
/// The text of a failed call, the reason of a server that cannot read its device file, or an error
/// of [`find`].
pub(crate) async fn find_on(
    server: &Server,
    client: &PortalClient,
    typed: &str,
) -> Result<(SurfaceKey, proto::Surface), String> {
    let config = client.client_config(Kind::Tui.name(), Os::current().name(), ConfigScope::Own);
    let own = Box::pin(answered(server, config)).await?.device_name;
    let presence = Box::pin(answered(server, client.presence_now())).await?;
    if !presence.records_error.is_empty() {
        return Err(presence.records_error);
    }
    let records = presence.records.into_iter();
    find(records.flat_map(|record| record.surfaces), &own, typed)
}

/// The surface of `surfaces` that `typed` names, and its ids. `own` is the name of the device of
/// the caller.
///
/// # Errors
///
/// The text of a name that no surface has, or of a server that gave no ids.
pub(crate) fn find(
    surfaces: impl IntoIterator<Item = proto::Surface>,
    own: &str,
    typed: &str,
) -> Result<(SurfaceKey, proto::Surface), String> {
    let (device, name) = typed.split_once('#').unwrap_or((own, typed));
    let surface = surfaces
        .into_iter()
        .find(|surface| surface.device == device && surface.name == name)
        .ok_or_else(|| unknown(typed))?;
    let ids = DeviceId::parse(&surface.device_id).zip(SurfaceId::parse(&surface.id));
    let (device, id) =
        ids.ok_or_else(|| format!("{typed}: the server gave no id for the surface, {NO_ID}"))?;
    Ok((SurfaceKey { device, id }, surface))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESK: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
    const LAPTOP: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAW";

    fn surface(device: &str, device_id: &str, id: &str) -> proto::Surface {
        proto::Surface {
            device: device.to_owned(),
            device_id: device_id.to_owned(),
            name: "chat".to_owned(),
            id: id.to_owned(),
            ..Default::default()
        }
    }

    /// The full name of the surface that `typed` finds for a caller on `desk`, or the error.
    fn found(typed: &str) -> Result<String, String> {
        let surfaces = vec![
            surface("desk", DESK, "01ARZ3NDEKTSV4RRFFQ69G5FAX"),
            surface("laptop", LAPTOP, "01ARZ3NDEKTSV4RRFFQ69G5FAY"),
        ];
        find(surfaces, "desk", typed).map(|(_, surface)| full(&surface))
    }

    #[test]
    fn a_name_with_no_device_is_of_the_caller() {
        assert_eq!(found("chat"), Ok("desk#chat".to_owned()));
        assert_eq!(found("laptop#chat"), Ok("laptop#chat".to_owned()));
    }

    #[test]
    fn an_unknown_name_is_in_the_error() {
        for typed in ["attic", "attic#chat", "laptop#attic"] {
            let expected = format!("{typed}: no surface has this name");
            assert_eq!(found(typed), Err(expected));
        }
    }
}
