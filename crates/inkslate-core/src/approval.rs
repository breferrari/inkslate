use serde::{Deserialize, Serialize};

use crate::random::random;
use crate::{Error, Result, hex};

/// The time limit of an approval that names none, in seconds.
pub const DEFAULT_LIMIT_SECS: u64 = 15 * 60;
/// The longest time limit an approval may have, in seconds.
pub const MAX_LIMIT_SECS: u64 = 24 * 60 * 60;

/// What an approval is asked with.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewApproval {
    /// Who asks.
    pub asker: String,
    /// What is asked.
    pub question: String,
    /// One line of context.
    #[serde(default)]
    pub context: String,
    /// Up to three facts, each a name and a value.
    #[serde(default)]
    pub facts: Vec<(String, String)>,
    /// Up to three lines of change.
    #[serde(default)]
    pub changes: Vec<String>,
    /// How long the owner has to answer, in seconds.
    #[serde(default)]
    pub limit_secs: Option<u64>,
}

/// Where an approval stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalState {
    /// Waiting for the owner.
    Pending,
    /// The owner approved.
    Approved,
    /// The owner rejected.
    Rejected,
    /// The asker took it back.
    Withdrawn,
    /// Nobody answered within the time limit.
    Expired,
}

impl ApprovalState {
    /// The state's name as outcomes and files write it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Withdrawn => "withdrawn",
            Self::Expired => "expired",
        }
    }
}

/// A decision an agent asked the owner for.
///
/// Times are seconds since the Unix epoch. A pending approval past its limit
/// reads as expired: nothing has to run for that to happen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    id: String,
    asker: String,
    question: String,
    context: String,
    facts: Vec<(String, String)>,
    changes: Vec<String>,
    asked_at: u64,
    limit_secs: u64,
    settled: Option<(ApprovalState, u64)>,
}

impl Approval {
    /// The most facts, and the most lines of change.
    pub const MAX_ROWS: usize = 3;
    /// The most characters in the asker's name.
    pub const MAX_ASKER: usize = 24;
    /// The most characters in the question.
    pub const MAX_QUESTION: usize = 80;
    /// The most characters in the line of context.
    pub const MAX_CONTEXT: usize = 96;
    /// The most characters in a fact's name.
    pub const MAX_FACT_NAME: usize = 16;
    /// The most characters in a fact's value.
    pub const MAX_FACT_VALUE: usize = 32;
    /// The most characters in a line of change.
    pub const MAX_CHANGE: usize = 48;

    /// A pending approval asked at `now`, with `id` naming it.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidApproval`] when a part is missing, too long, holds a
    /// line break, or the time limit is zero or over 24 hours.
    pub fn new(id: impl Into<String>, new: NewApproval, now: u64) -> Result<Self> {
        let asker = line("asker", &new.asker, Self::MAX_ASKER, true)?;
        let question = line("question", &new.question, Self::MAX_QUESTION, true)?;
        let context = line("context", &new.context, Self::MAX_CONTEXT, false)?;
        if new.facts.len() > Self::MAX_ROWS {
            return Err(invalid("at most three facts"));
        }
        if new.changes.len() > Self::MAX_ROWS {
            return Err(invalid("at most three lines of change"));
        }
        let facts = new
            .facts
            .iter()
            .map(|(name, value)| {
                Ok((
                    line("fact name", name, Self::MAX_FACT_NAME, true)?,
                    line("fact value", value, Self::MAX_FACT_VALUE, true)?,
                ))
            })
            .collect::<Result<_>>()?;
        let changes = new
            .changes
            .iter()
            .map(|change| line("change", change, Self::MAX_CHANGE, true))
            .collect::<Result<_>>()?;
        let limit_secs = new.limit_secs.unwrap_or(DEFAULT_LIMIT_SECS);
        if limit_secs == 0 || limit_secs > MAX_LIMIT_SECS {
            return Err(invalid("the time limit is from 1 second to 24 hours"));
        }
        Ok(Self {
            id: id.into(),
            asker,
            question,
            context,
            facts,
            changes,
            asked_at: now,
            limit_secs,
            settled: None,
        })
    }

    /// A pending approval asked at `now`, under a random id of 16 hex digits.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidApproval`] as [`Approval::new`], and
    /// [`Error::Random`] when the operating system cannot supply randomness.
    pub fn ask(new: NewApproval, now: u64) -> Result<Self> {
        Self::new(hex(&random::<8>()?), new, now)
    }

    /// The name the asker reads its outcome by.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Who asks.
    #[must_use]
    pub fn asker(&self) -> &str {
        &self.asker
    }

    /// What is asked.
    #[must_use]
    pub fn question(&self) -> &str {
        &self.question
    }

    /// The line of context, empty when none was given.
    #[must_use]
    pub fn context(&self) -> &str {
        &self.context
    }

    /// The facts, each a name and a value.
    #[must_use]
    pub fn facts(&self) -> &[(String, String)] {
        &self.facts
    }

    /// The lines of change.
    #[must_use]
    pub fn changes(&self) -> &[String] {
        &self.changes
    }

    /// When the time limit runs out.
    #[must_use]
    pub fn expires_at(&self) -> u64 {
        self.asked_at.saturating_add(self.limit_secs)
    }

    /// Where the approval stands at `now`, and since when.
    #[must_use]
    pub fn state(&self, now: u64) -> (ApprovalState, u64) {
        match self.settled {
            Some(settled) => settled,
            None if now >= self.expires_at() => (ApprovalState::Expired, self.expires_at()),
            None => (ApprovalState::Pending, self.asked_at),
        }
    }

    /// True while the owner can still answer.
    #[must_use]
    pub fn is_pending(&self, now: u64) -> bool {
        self.state(now).0 == ApprovalState::Pending
    }

    /// Settles a pending approval as approved, rejected or withdrawn.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidApproval`] when it is no longer pending at `now`, or
    /// `state` is not one a caller can settle it to.
    pub fn settle(&mut self, state: ApprovalState, now: u64) -> Result<()> {
        if matches!(state, ApprovalState::Pending | ApprovalState::Expired) {
            return Err(invalid(
                "an approval is settled by an answer or a withdrawal",
            ));
        }
        if !self.is_pending(now) {
            return Err(invalid("the approval is no longer pending"));
        }
        self.settled = Some((state, now));
        Ok(())
    }
}

fn invalid(reason: &str) -> Error {
    Error::InvalidApproval(reason.to_owned())
}

fn line(what: &str, text: &str, max: usize, required: bool) -> Result<String> {
    let text = text.trim();
    if required && text.is_empty() {
        return Err(Error::InvalidApproval(format!("the {what} is empty")));
    }
    if text.chars().count() > max {
        return Err(Error::InvalidApproval(format!(
            "the {what} is over {max} characters"
        )));
    }
    if text.chars().any(char::is_control) {
        return Err(Error::InvalidApproval(format!(
            "the {what} holds a line break or a control character"
        )));
    }
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> NewApproval {
        NewApproval {
            asker: "deploy-bot".to_owned(),
            question: "Ship build 412 to production?".to_owned(),
            ..NewApproval::default()
        }
    }

    #[test]
    fn asked_ids_differ() {
        let first = Approval::ask(asked(), 0).unwrap();
        let second = Approval::ask(asked(), 0).unwrap();
        assert_eq!(first.id().len(), 16);
        assert_ne!(first.id(), second.id());
    }

    #[test]
    fn default_limit_applies() {
        let approval = Approval::new("a1", asked(), 1_000).unwrap();
        assert_eq!(approval.expires_at(), 1_000 + DEFAULT_LIMIT_SECS);
        assert_eq!(approval.state(1_000), (ApprovalState::Pending, 1_000));
    }

    #[test]
    fn expires_without_a_call() {
        let approval = Approval::new("a1", asked(), 1_000).unwrap();
        let end = approval.expires_at();
        assert!(approval.is_pending(end - 1));
        assert_eq!(approval.state(end), (ApprovalState::Expired, end));
        assert_eq!(approval.state(end + 500), (ApprovalState::Expired, end));
    }

    #[test]
    fn settles_once() {
        let mut approval = Approval::new("a1", asked(), 1_000).unwrap();
        approval.settle(ApprovalState::Approved, 1_060).unwrap();
        assert_eq!(approval.state(9_999_999), (ApprovalState::Approved, 1_060));
        assert!(approval.settle(ApprovalState::Rejected, 1_061).is_err());
    }

    #[test]
    fn late_answer_refused() {
        let mut approval = Approval::new("a1", asked(), 1_000).unwrap();
        let end = approval.expires_at();
        assert!(approval.settle(ApprovalState::Approved, end).is_err());
        assert_eq!(approval.state(end).0, ApprovalState::Expired);
    }

    #[test]
    fn settle_needs_an_answer() {
        let mut approval = Approval::new("a1", asked(), 1_000).unwrap();
        assert!(approval.settle(ApprovalState::Pending, 1_001).is_err());
        assert!(approval.settle(ApprovalState::Expired, 1_001).is_err());
    }

    #[test]
    fn limits_are_checked() {
        let with = |change: fn(&mut NewApproval)| {
            let mut new = asked();
            change(&mut new);
            Approval::new("a1", new, 0)
        };
        assert!(with(|new| new.asker.clear()).is_err());
        assert!(with(|new| new.question = "  ".to_owned()).is_err());
        assert!(with(|new| new.question = "x".repeat(81)).is_err());
        assert!(with(|new| new.context = "one\ntwo".to_owned()).is_err());
        assert!(with(|new| new.facts = vec![(String::new(), "v".to_owned())]).is_err());
        assert!(with(|new| new.facts = vec![("n".to_owned(), "v".to_owned()); 4]).is_err());
        assert!(with(|new| new.changes = vec!["+ line".to_owned(); 4]).is_err());
        assert!(with(|new| new.limit_secs = Some(0)).is_err());
        assert!(with(|new| new.limit_secs = Some(MAX_LIMIT_SECS + 1)).is_err());
        assert!(with(|new| new.limit_secs = Some(MAX_LIMIT_SECS)).is_ok());
        assert!(with(|new| new.facts = vec![("n".to_owned(), "v".to_owned()); 3]).is_ok());
    }

    #[test]
    fn round_trips_json() {
        let mut approval = Approval::new("a1", asked(), 1_000).unwrap();
        approval.settle(ApprovalState::Rejected, 1_010).unwrap();
        let json = serde_json::to_string(&approval).unwrap();
        let back: Approval = serde_json::from_str(&json).unwrap();
        assert_eq!(back, approval);
    }
}
