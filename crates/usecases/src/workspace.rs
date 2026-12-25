//! M01 + M02. Bind request validation, credential handling and atomic operations.
use ninebiz_domain::{
    Fault, Result,
    crm::{Changes, Ingest, Lead, LeadPage},
    identity::{
        Accepted, Issued, MemberState, Preview, Role, Session, normalize_email,
        validate_new_password,
    },
    valid_id,
};
use ninebiz_ports::{
    Clock, EventSink, Secrets,
    store::{Auth, Issue, NewMember, Store},
};
use std::sync::Arc;

#[derive(Clone)]
pub struct Workspace {
    store: Arc<dyn Store>,
    secrets: Arc<dyn Secrets>,
    clock: Arc<dyn Clock>,
    updates: Arc<dyn EventSink>,
}

/// Session secrets are explicitly rendered by the HTTP adapter, never logged.
pub struct Login {
    pub session: Session,
    pub cookie: String,
    pub csrf: String,
}

/// Derived from a cookie. All store methods validate it against this workspace again.
pub struct Request<'a> {
    workspace: &'a Workspace,
    digest: String,
    request_id: &'a str,
    mutation_allowed: bool,
}

impl Workspace {
    pub fn new(
        store: Arc<dyn Store>,
        secrets: Arc<dyn Secrets>,
        clock: Arc<dyn Clock>,
        updates: Arc<dyn EventSink>,
    ) -> Self {
        Self {
            store,
            secrets,
            clock,
            updates,
        }
    }
    pub fn id(&self) -> &str {
        self.store.workspace_id()
    }
    pub fn request(&self) -> Result<String> {
        self.secrets.random()
    }

    pub fn login(&self, email: &str, password: &str, request_id: &str) -> Result<Login> {
        if !(1..=128).contains(&password.chars().count()) {
            return Err(Fault::ValidationFailed);
        }
        let email = normalize_email(email)?;
        let candidate = self.store.candidate(&email)?;
        let phc = candidate.as_ref().map(|c| c.phc.as_str());
        if !self.secrets.verify(password, phc) {
            return Err(Fault::SessionInvalid);
        }
        let actor = candidate.ok_or(Fault::SessionInvalid)?.actor;
        let cookie = self.secrets.random()?;
        let csrf = self.secrets.csrf(&cookie);
        let digest = self.secrets.digest(&cookie);
        let session = self.store.login(
            &Auth {
                digest: &digest,
                now: self.clock.now(),
                request_id,
            },
            &actor,
        )?;
        Ok(Login {
            session,
            cookie,
            csrf,
        })
    }

    pub fn user<'a>(
        &'a self,
        cookie: &str,
        csrf: Option<&str>,
        request_id: &'a str,
    ) -> Result<Request<'a>> {
        if !(32..=256).contains(&cookie.len()) {
            return Err(Fault::SessionInvalid);
        }
        let digest = self.secrets.digest(cookie);
        let mutation_allowed = csrf.is_some_and(|v| self.secrets.csrf_valid(cookie, v));
        Ok(Request {
            workspace: self,
            digest,
            request_id,
            mutation_allowed,
        })
    }
    pub fn me(&self, cookie: &str, request_id: &str) -> Result<(Session, String)> {
        let user = self.user(cookie, None, request_id)?;
        Ok((self.store.current(&user.auth())?, self.secrets.csrf(cookie)))
    }
    pub fn preview(&self, token: &str) -> Result<Preview> {
        if !(32..=256).contains(&token.len()) {
            return Err(Fault::InviteUnavailable);
        }
        self.store
            .preview(&self.secrets.digest(token), self.clock.now())
    }
    pub fn accept(
        &self,
        token: &str,
        email: &str,
        password: &str,
        request_id: &str,
    ) -> Result<Accepted> {
        let email = normalize_email(email)?;
        validate_new_password(password)?;
        self.preview(token)?;
        let password_phc = self.secrets.password_hash(password)?;
        let result = self.store.accept(NewMember {
            token_digest: &self.secrets.digest(token),
            email: &email,
            password_phc: &password_phc,
            now: self.clock.now(),
            request_id,
        })?;
        self.updates.changed();
        Ok(result)
    }
    pub fn ingest(&self, input: Ingest<'_>) -> Result<String> {
        if !valid_id(input.connection_id)
            || !valid_id(input.event_id)
            || !(1..=160).contains(&input.name.trim().chars().count())
            || input.contact.is_some_and(|v| v.chars().count() > 200)
        {
            return Err(Fault::ValidationFailed);
        }
        let id = self.store.ingest(input, self.clock.now())?;
        self.updates.changed();
        Ok(id)
    }
}

impl Request<'_> {
    fn auth(&self) -> Auth<'_> {
        Auth {
            digest: &self.digest,
            now: self.workspace.clock.now(),
            request_id: self.request_id,
        }
    }
    fn mutation(&self) -> Result<Auth<'_>> {
        if !self.mutation_allowed {
            return Err(Fault::Forbidden);
        }
        Ok(self.auth())
    }
    pub fn logout(&self) -> Result<()> {
        self.workspace.store.logout(&self.mutation()?)?;
        self.workspace.updates.changed();
        Ok(())
    }
    pub fn issue(&self, key: &str, role: Role, lead: Option<&str>) -> Result<Issued> {
        if !valid_id(key)
            || role == Role::Owner
            || lead.is_some_and(|l| !valid_id(l) || !role.frontline())
        {
            return Err(Fault::ValidationFailed);
        }
        let auth = self.mutation()?;
        let token = self.workspace.secrets.random()?;
        let token_digest = self.workspace.secrets.digest(&token);
        let r = self.workspace.store.issue(
            &auth,
            Issue {
                key,
                role,
                lead,
                token_digest: &token_digest,
            },
        )?;
        Ok(Issued {
            id: r.id,
            expires_at: r.expires_at,
            token: r.fresh.then_some(token),
        })
    }
    pub fn revoke(&self, id: &str) -> Result<()> {
        self.workspace.store.revoke(&self.mutation()?, id)
    }
    pub fn lock(&self, id: &str) -> Result<MemberState> {
        let member = self.workspace.store.member(&self.mutation()?, id, true)?;
        self.workspace.updates.changed();
        Ok(member)
    }
    pub fn member(&self, id: &str) -> Result<MemberState> {
        self.workspace.store.member(&self.auth(), id, false)
    }
    pub fn lead(&self, id: &str) -> Result<Lead> {
        self.workspace.store.lead(&self.auth(), id)
    }
    pub fn leads(&self, after: Option<&str>) -> Result<LeadPage> {
        if after.is_some_and(|v| !valid_id(v)) {
            return Err(Fault::InvalidRequest);
        }
        self.workspace.store.leads(&self.auth(), after)
    }
    pub fn changes(&self, cursor: &str, heartbeat: bool) -> Result<Changes> {
        if !(1..=256).contains(&cursor.len()) {
            return Err(Fault::CursorReset);
        }
        self.workspace
            .store
            .changes(&self.auth(), cursor, heartbeat)
    }
}
