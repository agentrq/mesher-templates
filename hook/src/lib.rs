//! A starting point for a hook: it takes a deploy service's webhook,
//! checks its signature, and writes `deploy.succeeded` or `deploy.failed`
//! for the environments a registration watches. Rename it, then replace
//! the request it reads and the events it writes with your service's.
//!
//! A host (mesher.sh or AgentRQ) runs the hook for each request to the
//! registration's URL. It has no network, files or environment, 32 MiB of
//! memory and 250 ms: it only checks the request and says what it means.

use mesher_hook_sdk::{
    EventOut, HandleInput, Input, InputType, Manifest, Output, svg_icon, valid_hmac_sha256,
};
use serde::Deserialize;
use serde_json::json;

/// The header the service signs a request with: `sha256=<hex HMAC-SHA256
/// of the body under the webhook secret>`, as GitHub does.
const SIGNATURE: &str = "x-signature-256";

/// What the hook is: its name, the inputs a registration gives it, and the
/// events it writes. A host reads it once, when the hook is added.
#[must_use]
pub fn manifest() -> Manifest {
    Manifest::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
        .description("Deploys that succeeded or failed. Checks X-Signature-256.")
        .icon(svg_icon(include_str!("../icon.svg")))
        // Every hook needs at least one required secret, and must check it.
        .input(
            Input::string("webhookSecret", "Webhook secret")
                .secret()
                .required(),
        )
        .input(
            Input::array(
                "environments",
                "Environments to watch (empty is all)",
                InputType::String,
            )
            .placeholder("production, staging"),
        )
        .event("deploy.succeeded", "A deploy finished")
        .event("deploy.failed", "A deploy failed")
}

/// A deploy service's request body.
#[derive(Debug, Deserialize)]
struct Deploy {
    id: String,
    status: String,
    service: String,
    environment: String,
    #[serde(default)]
    url: String,
}

/// What becomes of one request: refused when its signature is wrong,
/// accepted with no events when it is of no interest, else its event.
#[must_use]
pub fn handle(input: &HandleInput) -> Output {
    let request = &input.request;
    let secret = input.input_str("webhookSecret").unwrap_or_default();
    let signed = request
        .header(SIGNATURE)
        .and_then(|header| header.strip_prefix("sha256="))
        .is_some_and(|signature| valid_hmac_sha256(secret.as_bytes(), &request.body, signature));
    if !signed {
        return Output::reject("X-Signature-256 does not match the webhook secret");
    }
    let Ok(deploy) = serde_json::from_slice::<Deploy>(&request.body) else {
        return Output::reject("the body is not a deploy");
    };
    let environments = input.input_strs("environments");
    if !environments.is_empty() && !environments.contains(&deploy.environment.as_str()) {
        return Output::ignore(format!("{} is not watched", deploy.environment));
    }
    let (name, verb) = match deploy.status.as_str() {
        "succeeded" => ("deploy.succeeded", "deployed"),
        "failed" => ("deploy.failed", "failed to deploy"),
        other => return Output::ignore(format!("a deploy that is {other}")),
    };
    let event = EventOut::new(
        name,
        json!({
            "id": deploy.id,
            "service": deploy.service,
            "environment": deploy.environment,
            "url": deploy.url,
        }),
    )
    // The same deploy sent twice fires once.
    .dedup_key(&deploy.id)
    // One line that names it, such as a task's title.
    .subject(&format!(
        "{} {verb} to {}",
        deploy.service, deploy.environment
    ))
    // Questions an agent would ask, answered up front.
    .faq("Which service?", &deploy.service)
    .faq("Where are the logs?", &deploy.url);
    Output::accept(vec![event])
}

#[cfg(test)]
mod tests;
