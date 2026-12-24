//! Anmeldung über OIDC und Sitzung als Cookie (ADR-008 Abschnitt 1, QA-007).
//!
//! Die Endpunkte hier gehören zum Rand des Web-Prozesses und sind keine Operationen: Sie
//! sprechen mit dem Browser (Weiterleitungen, Cookies) und dem Identitätsdienst. Konten und
//! Sitzungen liegen in `chronos_core::session`, das Protokoll im Adapter `identity`.

pub(crate) mod cookie;
mod guard;

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{
    Router,
    body::Body,
    extract::{RawQuery, Request, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, REFERRER_POLICY, SET_COOKIE},
    },
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
};
use chronos_adapters::identity::{
    IdentityError, IdentityProvider, OidcClient, Secret, code_from_callback,
};
use chronos_core::session::{
    DEFAULT_OPERATOR_ROLE, SessionError, SessionKeys, SessionStore, SessionToken,
};
use chronos_core::{ErrorCode, Principal};
use serde::{Deserialize, Serialize};

use crate::api;
use guard::{HOME, origin_matches, origin_of, safe_return_to};

const LOGIN_PATH: &str = "/auth/login";
const CALLBACK_PATH: &str = "/auth/callback";
const LOGOUT_PATH: &str = "/auth/logout";
const BACKCHANNEL_LOGOUT_PATH: &str = "/auth/backchannel-logout";

/// Ein Logout-Token ist ein kleines JWT; der Endpunkt ist unauthentifiziert und liest deshalb nur
/// begrenzt.
const BACKCHANNEL_BODY_LIMIT: usize = 16 * 1024;
const FORM_CONTENT_TYPE: &str = "application/x-www-form-urlencoded";

const LOGIN_STATE_TTL: Duration = Duration::from_secs(10 * 60);

/// Der Browser behält das Cookie länger, als eine Sitzung im Leerlauf lebt (30 Tage): Über das
/// Ende der Sitzung entscheidet allein der Server, das Cookie läuft nie früher ab. 400 Tage ist
/// die Obergrenze, die Browser ohnehin durchsetzen.
const SESSION_COOKIE_MAX_AGE: Duration = Duration::from_secs(400 * 24 * 60 * 60);

/// Zweck für die Verschlüsselung des Anmeldezustands (`SessionKeys::seal_text`).
const LOGIN_STATE_PURPOSE: &str = "chronos-login-state";

/// Quelle der Zeit; Tests setzen sie, damit sie nicht warten müssen.
type Clock = Arc<dyn Fn() -> SystemTime + Send + Sync>;

/// Die öffentliche Adresse ist keine `http(s)`-Adresse mit Rechnernamen.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidPublicUrl;

impl std::fmt::Display for InvalidPublicUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("public URL must be an http or https URL with a host")
    }
}

impl std::error::Error for InvalidPublicUrl {}

/// Alles, was der Web-Prozess für Anmeldung und Sitzung braucht. Ohne `Auth` (nur außerhalb
/// der Produktion) gibt es weder `/auth/*` noch Sitzungen.
pub struct Auth {
    oidc: OidcClient,
    sessions: SessionStore,
    keys: SessionKeys,
    /// Herkunft der öffentlichen Adresse, `https://host[:port]`, ohne Pfad.
    origin: String,
    operator_role: String,
    clock: Clock,
}

impl Auth {
    /// `public_url` ist die Adresse, unter der Browser Chronos erreichen; daraus entstehen die
    /// Rücksprungadresse beim Identitätsdienst und der erlaubte `Origin`.
    pub fn new(
        public_url: &str,
        oidc: OidcClient,
        sessions: SessionStore,
        keys: SessionKeys,
    ) -> Result<Self, InvalidPublicUrl> {
        Ok(Self {
            oidc,
            sessions,
            keys,
            origin: origin_of(public_url).ok_or(InvalidPublicUrl)?,
            operator_role: DEFAULT_OPERATOR_ROLE.to_owned(),
            clock: Arc::new(SystemTime::now),
        })
    }

    /// Name der Rolle im ID-Token, die jemanden zum Betreiber macht (Standard
    /// [`DEFAULT_OPERATOR_ROLE`]).
    #[must_use]
    pub fn with_operator_role(mut self, role: impl Into<String>) -> Self {
        self.operator_role = role.into();
        self
    }

    #[must_use]
    pub fn with_clock(mut self, clock: impl Fn() -> SystemTime + Send + Sync + 'static) -> Self {
        self.clock = Arc::new(clock);
        self
    }

    fn now(&self) -> SystemTime {
        (self.clock)()
    }

    /// Löst das Sitzungs-Cookie der Anfrage auf. Unbekannte, beendete und abgelaufene Sitzungen
    /// sehen gleich aus ([`SessionLookup::Unknown`]).
    pub(crate) async fn lookup(&self, headers: &HeaderMap) -> Result<SessionLookup, SessionError> {
        let Some(value) = cookie::read(headers, cookie::SESSION) else {
            return Ok(SessionLookup::NoCookie);
        };
        let token = SessionToken::from_cookie_value(value);
        Ok(match self.sessions.resolve(&token, self.now()).await? {
            Some(principal) => SessionLookup::Found(principal),
            None => SessionLookup::Unknown,
        })
    }

    /// CSRF-Schutz: Schreibende Anfragen müssen von der öffentlichen Adresse kommen.
    pub(crate) fn allows_origin(&self, headers: &HeaderMap) -> bool {
        origin_matches(headers, &self.origin)
    }

    fn callback_url(&self) -> String {
        format!("{}{CALLBACK_PATH}", self.origin)
    }
}

pub(crate) enum SessionLookup {
    /// Die Anfrage trägt kein Sitzungs-Cookie.
    NoCookie,
    /// Das Cookie gehört zu keiner gültigen Sitzung.
    Unknown,
    Found(Principal),
}

pub(crate) fn routes(auth: Arc<Auth>) -> Router {
    let browser = Router::new()
        .route(LOGIN_PATH, get(login))
        .route(CALLBACK_PATH, get(callback))
        .route(LOGOUT_PATH, post(logout))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&auth),
            require_origin,
        ));
    // Der Identitätsdienst ruft diesen Endpunkt auf, nicht der Browser: weder Cookie noch `Origin`.
    // Er steht deshalb bewusst außerhalb der Origin-Prüfung; das Token ist der Nachweis.
    let identity_service = Router::new().route(BACKCHANNEL_LOGOUT_PATH, post(backchannel_logout));
    browser.merge(identity_service).with_state(auth)
}

/// Was der Browser zwischen Weiterleitung und Rückkehr bei sich trägt, verschlüsselt im Cookie.
/// Die Felder sind Geheimnisse (der Verifier ersetzt PKCE nur, solange niemand ihn kennt), und
/// deshalb gibt es kein `Debug`.
#[derive(Serialize, Deserialize)]
struct LoginState {
    state: String,
    nonce: String,
    pkce_verifier: String,
    return_to: String,
    /// Sekunden seit der Unix-Epoche; das Cookie-Alter allein genügt nicht, es steuert der Client.
    expires_at: u64,
}

fn unix_seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

pub(crate) const NO_STORE: HeaderValue = HeaderValue::from_static("no-store");

fn redirect(location: &str, cookies: impl IntoIterator<Item = HeaderValue>) -> Response {
    let mut response = Response::new(Body::empty());
    *response.status_mut() = StatusCode::SEE_OTHER;
    let headers = response.headers_mut();
    headers.insert(
        LOCATION,
        HeaderValue::from_str(location).unwrap_or(HeaderValue::from_static(HOME)),
    );
    headers.insert(CACHE_CONTROL, NO_STORE);
    for cookie in cookies {
        headers.append(SET_COOKIE, cookie);
    }
    response
}

/// Zielseiten für Fehler der Anmeldung. Die Ursache steht im Log, nie in der Adresse.
#[derive(Clone, Copy)]
enum Failure {
    /// Der Dienst war nicht erreichbar oder antwortete unbrauchbar, oder die Anfrage ist
    /// ungültig (fremder `state`, fehlender Anmeldezustand).
    Failed,
    /// Der Dienst hat die Anmeldung abgelehnt.
    Denied,
}

impl Failure {
    const fn location(self) -> &'static str {
        match self {
            Self::Failed => "/?login=failed",
            Self::Denied => "/?login=denied",
        }
    }
}

async fn login(State(auth): State<Arc<Auth>>, RawQuery(query): RawQuery) -> Response {
    let requested = query.as_deref().and_then(|query| {
        url::form_urlencoded::parse(query.as_bytes())
            .find(|(key, _)| key == "return_to")
            .map(|(_, value)| value.into_owned())
    });
    let return_to = safe_return_to(requested.as_deref()).to_owned();
    match start_login(&auth, return_to).await {
        Ok((location, state_cookie)) => redirect(&location, [state_cookie]),
        Err(cause) => {
            tracing::warn!(%cause, "login could not be started");
            redirect(Failure::Failed.location(), [])
        }
    }
}

async fn start_login(auth: &Auth, return_to: String) -> Result<(String, HeaderValue), String> {
    let request = auth
        .oidc
        .begin_login(&auth.callback_url())
        .await
        .map_err(|error| error.to_string())?;
    let state = LoginState {
        state: request.state,
        nonce: request.nonce,
        pkce_verifier: request.pkce_verifier.expose().to_owned(),
        return_to,
        expires_at: unix_seconds(auth.now() + LOGIN_STATE_TTL),
    };
    let json = serde_json::to_vec(&state).map_err(|error| error.to_string())?;
    let sealed = auth
        .keys
        .seal_text(&json, LOGIN_STATE_PURPOSE)
        .map_err(|error| error.to_string())?;
    let cookie = cookie::set(cookie::LOGIN_STATE, &sealed, LOGIN_STATE_TTL)
        .ok_or("login state is not a valid cookie value")?;
    Ok((request.url, cookie))
}

async fn callback(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    // Der Anmeldezustand gilt für genau einen Versuch, gleich wie er endet.
    let clear_state = cookie::clear(cookie::LOGIN_STATE);
    match finish_login(&auth, &headers, query.as_deref().unwrap_or_default()).await {
        Ok((token, return_to)) => {
            match cookie::set(cookie::SESSION, token.as_str(), SESSION_COOKIE_MAX_AGE) {
                Some(session) => redirect(&return_to, [clear_state, session]),
                None => {
                    tracing::error!("session token is not a valid cookie value");
                    redirect(Failure::Failed.location(), [clear_state])
                }
            }
        }
        Err((failure, cause)) => {
            tracing::warn!(%cause, "login failed");
            redirect(failure.location(), [clear_state])
        }
    }
}

async fn finish_login(
    auth: &Auth,
    headers: &HeaderMap,
    query: &str,
) -> Result<(SessionToken, String), (Failure, String)> {
    let failed = |cause: &str| (Failure::Failed, cause.to_owned());
    let sealed =
        cookie::read(headers, cookie::LOGIN_STATE).ok_or_else(|| failed("no login state"))?;
    let plain = auth
        .keys
        .open_text(&sealed, LOGIN_STATE_PURPOSE)
        .map_err(|error| (Failure::Failed, format!("login state unreadable: {error}")))?;
    let saved: LoginState =
        serde_json::from_slice(&plain).map_err(|_| failed("login state malformed"))?;
    if unix_seconds(auth.now()) > saved.expires_at {
        return Err(failed("login state expired"));
    }

    let mut returned_state = None;
    let mut service_error = false;
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        match key.as_ref() {
            "state" => returned_state = Some(value.into_owned()),
            "error" => service_error = true,
            _ => {}
        }
    }
    if returned_state.as_deref() != Some(saved.state.as_str()) {
        return Err(failed("state does not match"));
    }
    if service_error {
        return Err((Failure::Denied, "identity service refused the login".into()));
    }
    let code = code_from_callback(query, &saved.state)
        .map_err(|error| (Failure::Failed, error.to_string()))?;

    let login = auth
        .oidc
        .complete_login(
            &code,
            &Secret::new(saved.pkce_verifier),
            &saved.nonce,
            &auth.callback_url(),
        )
        .await
        .map_err(|error| {
            let failure = match error {
                IdentityError::Rejected(_) => Failure::Denied,
                _ => Failure::Failed,
            };
            (failure, error.to_string())
        })?;
    let token = auth
        .sessions
        .sign_in(
            &login.subject,
            login.display_name.as_deref(),
            login.roles.contains(&auth.operator_role),
            Some(&login.session_id),
            login.refresh_token.expose(),
            Some(login.id_token.expose()),
            auth.now(),
        )
        .await
        .map_err(|error| (Failure::Failed, error.to_string()))?;
    Ok((token, saved.return_to))
}

/// Schreibende Anfragen (alles außer `GET`, `HEAD`, `OPTIONS`, `TRACE`) ohne den `Origin` der
/// öffentlichen Adresse antwortet der Server mit 403, bevor er irgendetwas liest oder ändert.
pub(crate) async fn require_origin(
    State(auth): State<Arc<Auth>>,
    request: Request,
    next: Next,
) -> Response {
    if !request.method().is_safe() && !auth.allows_origin(request.headers()) {
        return api::error_response(ErrorCode::InvalidOrigin);
    }
    next.run(request).await
}

async fn logout(State(auth): State<Arc<Auth>>, headers: HeaderMap) -> Response {
    let session = cookie::read(&headers, cookie::SESSION).map(SessionToken::from_cookie_value);
    // Muss vor dem Beenden gelesen werden: Danach ist die Sitzung samt Token weg. Ein Lesefehler
    // verhindert das Abmelden nicht, die Person bestätigt dann beim Identitätsdienst.
    let id_token = match &session {
        Some(token) => auth.sessions.id_token(token).await.unwrap_or_else(|error| {
            tracing::warn!(%error, "ID token could not be read for logout");
            None
        }),
        None => None,
    };
    if let Some(token) = &session
        && let Err(error) = auth.sessions.end(token).await
    {
        // Das Cookie bleibt: Die Sitzung gilt weiter, und die Person soll es merken.
        tracing::error!(%error, "session could not be ended");
        return api::error_response(ErrorCode::Internal);
    }
    let location = match auth
        .oidc
        .end_session_url(&format!("{}{HOME}", auth.origin), id_token.as_deref())
        .await
    {
        Ok(url) => url,
        Err(error) => {
            tracing::warn!(%error, "identity service session could not be ended");
            HOME.to_owned()
        }
    };
    let mut response = redirect(&location, [cookie::clear(cookie::SESSION)]);
    // Die Adresse enthält das ID-Token; sie darf nirgends als Referrer weitergegeben werden.
    response
        .headers_mut()
        .insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    response
}

/// OIDC Back-Channel Logout 1.0: Der Identitätsdienst beendet Sitzungen sofort. Die Antwort nennt
/// nie den Grund und nie Token-Inhalte; die Ursache steht im Log.
async fn backchannel_logout(State(auth): State<Arc<Auth>>, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let is_form = parts
        .headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case(FORM_CONTENT_TYPE));
    if !is_form {
        tracing::warn!("back-channel logout refused: not a form body");
        return backchannel_reply(StatusCode::BAD_REQUEST);
    }
    let Ok(body) = axum::body::to_bytes(body, BACKCHANNEL_BODY_LIMIT).await else {
        tracing::warn!("back-channel logout refused: body unreadable or too large");
        return backchannel_reply(StatusCode::BAD_REQUEST);
    };
    let mut tokens = url::form_urlencoded::parse(&body)
        .filter(|(key, _)| key == "logout_token")
        .map(|(_, value)| value.into_owned());
    let (Some(token), None) = (tokens.next(), tokens.next()) else {
        tracing::warn!("back-channel logout refused: `logout_token` missing or repeated");
        return backchannel_reply(StatusCode::BAD_REQUEST);
    };

    let target = match auth.oidc.verify_logout_token(&token).await {
        Ok(target) => target,
        Err(IdentityError::Unavailable) => {
            tracing::warn!("back-channel logout failed: identity service unavailable");
            return backchannel_reply(StatusCode::INTERNAL_SERVER_ERROR);
        }
        Err(cause) => {
            tracing::warn!(%cause, "back-channel logout refused: invalid logout token");
            return backchannel_reply(StatusCode::BAD_REQUEST);
        }
    };
    // `sid` nennt genau die Sitzung beim Identitätsdienst; nur ohne `sid` gilt es für die Person.
    let ended = match (&target.session_id, &target.subject) {
        (Some(session_id), _) => auth.sessions.end_by_oidc_session(session_id).await,
        (None, Some(subject)) => auth.sessions.end_by_subject(subject).await,
        (None, None) => Ok(0),
    };
    match ended {
        Ok(count) => {
            tracing::info!(count, "back-channel logout ended sessions");
            backchannel_reply(StatusCode::OK)
        }
        Err(error) => {
            tracing::error!(%error, "back-channel logout could not end sessions");
            backchannel_reply(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

fn backchannel_reply(status: StatusCode) -> Response {
    let mut response = Response::new(Body::empty());
    *response.status_mut() = status;
    response.headers_mut().insert(CACHE_CONTROL, NO_STORE);
    response
}
