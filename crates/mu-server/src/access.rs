//! Who can make which call: the caller of a connection, its scope, and the check before each
//! call of the API. `access/policy.cedar` holds the scope that each service needs.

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
use tokio::net::UnixListener;

use crate::service::{call_span, failed};

/// The rules of the check.
const POLICY: &str = include_str!("access/policy.cedar");

/// What a caller can do. Each scope allows what the scopes before it allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    /// Read the state of the server and its worlds.
    Read,
    /// Play in the worlds, change the layouts, and reload the configuration.
    Play,
    /// Change the worlds and the secrets, and control the server.
    Owner,
}

impl Scope {
    /// Each scope, from the lowest to the highest.
    const ALL: [Self; 3] = [Self::Read, Self::Play, Self::Owner];

    const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Play => "play",
            Self::Owner => "owner",
        }
    }
}

/// The kind of the listener that a connection came through.
#[derive(Clone, Copy, Debug)]
enum ListenerKind {
    /// The Unix socket of the server.
    Unix,
}

/// The caller of each request of one connection. The type of the listener decides it, so no
/// header and no field of a request can change it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Caller {
    listener: ListenerKind,
    scope: Scope,
}

impl Caller {
    /// The caller that a listener gave to the connection of a request with `extensions`.
    pub(crate) fn of(extensions: &Extensions) -> Option<Self> {
        extensions
            .get::<ConnectInfo<Self>>()
            .map(|ConnectInfo(caller)| *caller)
    }

    /// A caller on the Unix socket with `scope`.
    #[cfg(test)]
    pub(crate) const fn with_scope(scope: Scope) -> Self {
        Self {
            listener: ListenerKind::Unix,
            scope,
        }
    }

    /// The name of the listener.
    pub(crate) const fn listener(self) -> &'static str {
        match self.listener {
            ListenerKind::Unix => "unix",
        }
    }

    /// The name of the scope.
    pub(crate) const fn scope(self) -> &'static str {
        self.scope.as_str()
    }
}

impl Connected<IncomingStream<'_, UnixListener>> for Caller {
    fn connect_info(_: IncomingStream<'_, UnixListener>) -> Self {
        Self {
            listener: ListenerKind::Unix,
            scope: Scope::Owner,
        }
    }
}

/// The check before each call of the API: Cedar decides it for the scope of the caller and the
/// service of the call.
pub(crate) struct Access {
    authorizer: Authorizer,
    policies: PolicySet,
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
        }
    }

    /// Whether a rule lets `caller` call `service`. A question that Cedar cannot read gets a no.
    fn allows(&self, caller: Caller, service: &str) -> bool {
        question(caller, service).is_ok_and(|(request, entities)| {
            let answer = self
                .authorizer
                .is_authorized(&request, &self.policies, &entities);
            answer.decision() == Decision::Allow
        })
    }

    /// The refusal of a call of `service` by `caller`, or none for an allowed call.
    fn refusal(&self, caller: Caller, service: &str) -> Option<ConnectError> {
        if self.allows(caller, service) {
            return None;
        }
        let needed = Scope::ALL
            .into_iter()
            .find(|&scope| self.allows(Caller { scope, ..caller }, service));
        Some(ConnectError::permission_denied(match needed {
            Some(needed) => format!(
                "this needs the scope {}, and this client has the scope {}",
                needed.as_str(),
                caller.scope()
            ),
            None => "no scope allows this call".to_owned(),
        }))
    }

    /// Checks one call. A refused call gets its span here, because no handler runs for it.
    fn check(&self, spec: Spec, caller: Option<Caller>) -> Result<(), ConnectError> {
        let error = match caller {
            Some(caller) => self.refusal(caller, spec.service()),
            None => Some(ConnectError::unauthenticated(
                "the server does not know the caller of this call",
            )),
        };
        let Some(error) = error else {
            return Ok(());
        };
        let span = call_span(spec, caller);
        failed(&span, &error);
        if let Some(caller) = caller {
            span.in_scope(|| {
                tracing::warn!(
                    "the server refused a call for its scope: service {}, method {}, listener {}, scope {}",
                    spec.service(),
                    spec.method(),
                    caller.listener(),
                    caller.scope()
                );
            });
        }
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

/// The question to Cedar whether `caller` can call `service`.
fn question(caller: Caller, service: &str) -> Result<(Request, Entities), Box<dyn Error>> {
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
        uid("Action", service)?,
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
