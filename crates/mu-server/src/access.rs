//! Who can make which call: the caller of a connection, its scope, and the check before each
//! call of the API. `access/policy.cedar` holds the scope that each service needs, and for the
//! surfaces the scope of each call.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::error::Error;

use axum::extract::connect_info::{ConnectInfo, Connected};
use axum::http::{Extensions, StatusCode};
use axum::serve::IncomingStream;
use cedar_policy::{
    Authorizer, Context, Decision, Entities, Entity, EntityId, EntityUid, PolicySet, Request,
    RestrictedExpression,
};
use connectrpc::{ConnectError, Interceptor, RequestHead, Spec};
use mu_config::DeviceName;
use tokio::net::UnixListener;
use tokio::sync::watch;

use crate::devices::id::DeviceId;
use crate::service::{call_span, failed};
use crate::warnings::Warnings;

/// The rules of the check.
const POLICY: &str = include_str!("access/policy.cedar");

/// What a caller can do. Each scope allows what the scopes before it allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Read the state of the server and its worlds.
    Read,
    /// Play in the worlds, change the layouts, and reload the configuration.
    Play,
    /// Change the worlds, the secrets, the devices and the surfaces, and control the server. Only a
    /// caller on the host opens a pairing.
    Owner,
}

impl Scope {
    /// Each scope, from the lowest to the highest.
    const ALL: [Self; 3] = [Self::Read, Self::Play, Self::Owner];

    /// The name of the scope.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Play => "play",
            Self::Owner => "owner",
        }
    }

    /// The scope with the name `name`.
    #[must_use]
    pub fn of_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scope| scope.as_str() == name)
    }
}

/// The kind of the listener that a connection came through.
#[derive(Clone, Copy, Debug)]
enum ListenerKind {
    /// The Unix socket of the server.
    Unix,
    /// The iroh endpoint of the server.
    Iroh,
}

/// The caller of each request of one connection. The listener decides it, so no header and no field
/// of a request can change it. The scope of a device stays for the life of its connection, so
/// a new pairing must end the old connections.
#[derive(Clone, Debug)]
pub(crate) struct Caller {
    listener: ListenerKind,
    scope: Scope,
    /// The id of a paired device, and its name, which a rename changes.
    device: Option<(DeviceId, watch::Receiver<DeviceName>)>,
}

impl Caller {
    /// The caller that a listener gave to the connection of a request with `extensions`.
    pub(crate) fn of(extensions: &Extensions) -> Option<&Self> {
        extensions
            .get::<ConnectInfo<Self>>()
            .map(|ConnectInfo(caller)| caller)
    }

    /// The paired device `id` with the scope `scope`, over iroh. `name` gives its current name.
    pub(crate) const fn device_over_iroh(
        id: DeviceId,
        name: watch::Receiver<DeviceName>,
        scope: Scope,
    ) -> Self {
        Self {
            listener: ListenerKind::Iroh,
            scope,
            device: Some((id, name)),
        }
    }

    /// A caller on the Unix socket with `scope`.
    #[cfg(test)]
    pub(crate) const fn with_scope(scope: Scope) -> Self {
        Self {
            listener: ListenerKind::Unix,
            scope,
            device: None,
        }
    }

    /// Whether the caller is on the machine of the server.
    pub(crate) const fn is_on_host(&self) -> bool {
        matches!(self.listener, ListenerKind::Unix)
    }

    /// The name of the listener.
    pub(crate) const fn listener(&self) -> &'static str {
        match self.listener {
            ListenerKind::Unix => "unix",
            ListenerKind::Iroh => "iroh",
        }
    }

    /// The name of the scope.
    pub(crate) const fn scope(&self) -> &'static str {
        self.scope.as_str()
    }

    /// The name of the paired device now, or none on the Unix socket.
    pub(crate) fn device(&self) -> Option<DeviceName> {
        self.device.as_ref().map(|(_, name)| name.borrow().clone())
    }

    /// The id of the paired device, or none on the Unix socket.
    pub(crate) fn id(&self) -> Option<DeviceId> {
        self.device.as_ref().map(|(id, _)| *id)
    }
}

impl Connected<IncomingStream<'_, UnixListener>> for Caller {
    fn connect_info(_: IncomingStream<'_, UnixListener>) -> Self {
        Self {
            listener: ListenerKind::Unix,
            scope: Scope::Owner,
            device: None,
        }
    }
}

/// The answer of Cedar to one question.
enum Answer {
    /// A rule permits the call.
    Allowed,
    /// No rule permits the call.
    Refused,
    /// Cedar cannot decide, with the text of its error.
    Failed(String),
}

/// The check before each call of the API: Cedar decides it for the scope and the listener of the
/// caller, and for the service of the call. For [`BY_CALL`], it also decides for the call.
pub(crate) struct Access {
    authorizer: Authorizer,
    policies: PolicySet,
    /// The limit of the warnings about refused calls.
    warnings: Warnings,
}

impl Access {
    /// The check with the rules of the binary.
    pub(crate) fn new() -> Self {
        let policies = POLICY
            .parse()
            .unwrap_or_else(|error| unreachable!("the policy of the binary is valid: {error}"));
        Self {
            authorizer: Authorizer::new(),
            policies,
            warnings: Warnings::default(),
        }
    }

    /// What the rules say about a call with `action` with `scope` through `listener`.
    fn ask(&self, listener: ListenerKind, scope: Scope, action: &str) -> Answer {
        let caller = Caller {
            listener,
            scope,
            device: None,
        };
        let (request, entities) = match question(&caller, action) {
            Ok(question) => question,
            Err(error) => return Answer::Failed(error.to_string()),
        };
        let answer = self
            .authorizer
            .is_authorized(&request, &self.policies, &entities);
        // Cedar skips a rule that fails, so an answer with an error is no decision.
        if let Some(error) = answer.diagnostics().errors().next() {
            return Answer::Failed(error.to_string());
        }
        match answer.decision() {
            Decision::Allow => Answer::Allowed,
            Decision::Deny => Answer::Refused,
        }
    }

    /// Whether the rules allow a call with `action` with `scope` through `listener`.
    fn allows(&self, listener: ListenerKind, scope: Scope, action: &str) -> bool {
        matches!(self.ask(listener, scope, action), Answer::Allowed)
    }

    /// The text of the refusal of a call with `action` by `caller`.
    fn reason(&self, caller: &Caller, action: &str) -> String {
        let listener = caller.listener;
        let needed = Scope::ALL
            .into_iter()
            .find(|&scope| self.allows(listener, scope, action));
        match needed {
            Some(needed) => format!(
                "this needs the scope {}, and this client has the scope {}",
                needed.as_str(),
                caller.scope()
            ),
            None if self.allows(ListenerKind::Unix, Scope::Owner, action) => {
                "this works only on the host of the server".to_owned()
            }
            None => "no scope allows this call".to_owned(),
        }
    }

    /// Checks one call. A refused call gets its span here, because no handler runs for it.
    fn check(&self, spec: Spec, caller: Option<&Caller>) -> Result<(), ConnectError> {
        let span = || call_span(spec, caller);
        let Some(caller) = caller else {
            let error =
                ConnectError::unauthenticated("the server does not know the caller of this call");
            failed(&span(), &error);
            return Err(error);
        };
        let (service, method) = (spec.service(), spec.method());
        let action = action_of(service, method);
        let error = match self.ask(caller.listener, caller.scope, &action) {
            Answer::Allowed => return Ok(()),
            Answer::Refused => ConnectError::permission_denied(self.reason(caller, &action)),
            Answer::Failed(reason) => {
                let error = ConnectError::internal("the server could not check this call");
                let span = span();
                failed(&span, &error);
                span.in_scope(|| {
                    tracing::error!(
                        "the server could not check a call: service {service}, method {method}: {reason}"
                    );
                });
                return Err(error);
            }
        };
        let span = span();
        failed(&span, &error);
        span.in_scope(|| {
            let device = caller
                .device()
                .map_or_else(String::new, |device| format!(", device {device}"));
            self.warnings.refusal(|end| {
                tracing::warn!(
                    "the server refused a call for its scope: service {service}, method {method}, listener {}, scope {}{device}{end}",
                    caller.listener(),
                    caller.scope()
                );
            });
        });
        Err(error)
    }
}

#[connectrpc::async_trait]
impl Interceptor for Access {
    async fn intercept_head(&self, head: &mut RequestHead<'_>) -> Result<(), ConnectError> {
        // Each registered method has a `Spec`, so a request with none names no call.
        let Some(spec) = head.spec() else {
            let path = head.path().trim_start_matches('/');
            let error = ConnectError::unimplemented(format!("method not found: {path}"));
            return Err(error.with_http_status(StatusCode::NOT_FOUND));
        };
        self.check(spec, Caller::of(head.extensions()))
    }
}

/// The service whose calls need more than one scope, so each of its calls is an action of its own in
/// the policy.
const BY_CALL: &str = "mu.v1.SurfaceService";

/// The name of the action in the policy for the call `method` of `service`.
fn action_of<'a>(service: &'a str, method: &str) -> Cow<'a, str> {
    if service == BY_CALL {
        Cow::Owned(format!("{service}/{method}"))
    } else {
        Cow::Borrowed(service)
    }
}

/// The question to Cedar whether `caller` can make a call with `action`.
fn question(caller: &Caller, action: &str) -> Result<(Request, Entities), Box<dyn Error>> {
    let [read, play, owner] = Scope::ALL.map(|scope| uid("Scope", scope.as_str()));
    let (read, play, owner) = (read?, play?, owner?);
    let principal = uid("Caller", "caller")?;
    let listener = RestrictedExpression::new_string(caller.listener().to_owned());
    let entities = Entities::from_entities(
        [
            Entity::new_no_attrs(read.clone(), HashSet::new()),
            Entity::new_no_attrs(play.clone(), HashSet::from([read])),
            Entity::new_no_attrs(owner, HashSet::from([play])),
            Entity::new(
                principal.clone(),
                HashMap::from([("listener".to_owned(), listener)]),
                HashSet::from([uid("Scope", caller.scope())?]),
            )?,
        ],
        None,
    )?;
    let request = Request::new(
        principal,
        uid("Action", action)?,
        uid("Server", "mu")?,
        Context::empty(),
        None,
    )?;
    Ok((request, entities))
}

/// The entity `id` of the type `kind`.
fn uid(kind: &str, id: &str) -> Result<EntityUid, Box<dyn Error>> {
    Ok(EntityUid::from_type_name_and_id(
        kind.parse()?,
        EntityId::new(id),
    ))
}

#[cfg(test)]
mod tests;
