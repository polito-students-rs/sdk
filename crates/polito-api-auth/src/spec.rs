//! Data from the OpenAPI document: servers and per-operation security.
//!
//! Generated from `spec/templates/spec.mustache`: edit the template, not this file.

/// A server declared in `servers`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Server {
    pub url: &'static str,
    pub description: &'static str,
}

/// One alternative of a `security` list: the names of the schemes that must
/// all be satisfied. An empty requirement (`{}`) means anonymous access.
pub type SecurityRequirement = &'static [&'static str];

/// An operation declared in `paths`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    pub operation_id: Option<&'static str>,
    /// Uppercase HTTP method, e.g. `GET`.
    pub method: &'static str,
    /// Path template relative to the server URL, e.g. `/courses/{courseId}`.
    pub path: &'static str,
    /// Operation-level `security`; `None` inherits [`GLOBAL_SECURITY`].
    pub security: Option<&'static [SecurityRequirement]>,
}

impl Operation {
    /// Security that applies to the operation, after inheritance.
    pub fn effective_security(&self) -> &'static [SecurityRequirement] {
        match self.security {
            Some(security) => security,
            None => GLOBAL_SECURITY,
        }
    }

    /// True when the operation can be called without credentials: no
    /// requirement at all, or an empty alternative (`security: [{}]`).
    pub fn allows_anonymous(&self) -> bool {
        let security = self.effective_security();
        security.is_empty() || security.iter().any(|requirement| requirement.is_empty())
    }
}

/// Servers in declaration order.
pub const SERVERS: &[Server] = &[
    Server {
        url: r#"https://app.didattica.polito.it/api"#,
        description: r#"Production server"#,
    },
    Server {
        url: r#"https://app.didattica.polito.it/mock/api"#,
        description: r#"Mock server (uses example data)"#,
    },
];

/// The first server is the default one, as in the OpenAPI specification.
pub const DEFAULT_SERVER: &Server = &SERVERS[0];

/// Top-level `security`.
pub const GLOBAL_SECURITY: &[SecurityRequirement] = &[&[r#"BearerAuth"#]];

/// Every operation, in declaration order.
pub const OPERATIONS: &[Operation] = &[
    Operation {
        operation_id: Some(r#"Auth_appInfo"#),
        path: r#"/auth/client"#,
        security: None,
        method: "PATCH",
    },
    Operation {
        operation_id: Some(r#"Auth_login"#),
        path: r#"/auth/login"#,
        security: Some(&[&[]]),
        method: "POST",
    },
    Operation {
        operation_id: Some(r#"Auth_logout"#),
        path: r#"/auth/logout"#,
        security: None,
        method: "DELETE",
    },
    Operation {
        operation_id: Some(r#"Mfa_fetchChallenge"#),
        path: r#"/auth/mfa/challenge"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"Mfa_enrolMfa"#),
        path: r#"/auth/mfa/enrol"#,
        security: None,
        method: "POST",
    },
    Operation {
        operation_id: Some(r#"Mfa_getMfaStatus"#),
        path: r#"/auth/mfa/status"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"Mfa_validateMfa"#),
        path: r#"/auth/mfa/validate"#,
        security: None,
        method: "POST",
    },
    Operation {
        operation_id: Some(r#"Profile_getProfile"#),
        path: r#"/auth/profile"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"Profile_getProfilePicture"#),
        path: r#"/auth/profile/picture"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"Profile_getAccessToken"#),
        path: r#"/auth/profile/token"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"ServiceLink_getLiveClassLink"#),
        path: r#"/auth/serviceLink/liveClass/{meetingID}"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"ServiceLink_getMailLink"#),
        path: r#"/auth/serviceLink/mail"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"ServiceLink_getMoodleLink"#),
        path: r#"/auth/serviceLink/moodle/{course}"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"ServiceLink_getSmartCardLink"#),
        path: r#"/auth/serviceLink/smartcard"#,
        security: None,
        method: "GET",
    },
    Operation {
        operation_id: Some(r#"Auth_switchCareer"#),
        path: r#"/auth/switch-career"#,
        security: None,
        method: "POST",
    },
];
