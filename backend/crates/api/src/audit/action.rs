//! O catálogo das ações: `domínio.ação`, no passado, snake_case. Uma ação por
//! verbo sobre o recurso, nunca uma por campo (o que mudou vai em `changes`).
//! A lista é a mesma do check `audit_events_action` da migration: ação nova
//! pede uma linha aqui e uma migration que troque o check.

use serde::Serialize;
use utoipa::ToSchema;

/// Define o enum, o código de cada variante e a lista inteira, de uma vez só.
/// O código entra como `tt`, não `literal`: o `literal` chega ao derive do
/// `ToSchema` num grupo invisível, e ele ignora o `rename`.
macro_rules! actions {
    ($($variant:ident = $code:tt,)*) => {
        /// O que aconteceu, como `domínio.ação` (o domínio é o módulo da API).
        #[derive(Serialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Action {
            $(#[serde(rename = $code)] $variant,)*
        }

        impl Action {
            /// Todas, na ordem do catálogo.
            pub const ALL: &'static [Action] = &[$(Action::$variant,)*];

            /// O código gravado e devolvido (`member.role_changed`).
            pub const fn code(self) -> &'static str {
                match self {
                    $(Action::$variant => $code,)*
                }
            }
        }
    };
}

actions! {
    AccountCreated = "account.created",
    AccountSignedIn = "account.signed_in",
    AccountSignInFailed = "account.sign_in_failed",
    AccountSessionRevoked = "account.session_revoked",
    AccountPasswordSet = "account.password_set",
    AccountPasswordChanged = "account.password_changed",
    AccountPasswordRemoved = "account.password_removed",
    AccountEmailChanged = "account.email_changed",
    AccountIdentityLinked = "account.identity_linked",
    AccountIdentityUnlinked = "account.identity_unlinked",
    AccountProfileChanged = "account.profile_changed",
    AccountDataExported = "account.data_exported",
    AccountDeletionScheduled = "account.deletion_scheduled",
    AccountDeletionCancelled = "account.deletion_cancelled",
    AccountDeleted = "account.deleted",
    TenantCreated = "tenant.created",
    TenantSettingsChanged = "tenant.settings_changed",
    TenantOwnershipTransferred = "tenant.ownership_transferred",
    TenantDeletionScheduled = "tenant.deletion_scheduled",
    TenantDeletionCancelled = "tenant.deletion_cancelled",
    TenantDeleted = "tenant.deleted",
    MemberJoined = "member.joined",
    MemberLeft = "member.left",
    MemberRemoved = "member.removed",
    MemberRoleChanged = "member.role_changed",
    MemberNicknameChanged = "member.nickname_changed",
    InviteRotated = "invite.rotated",
    DiscordWebhookChanged = "discord.webhook_changed",
    RatingSettingsChanged = "rating.settings_changed",
    RatingAdjusted = "rating.adjusted",
    TournamentCreated = "tournament.created",
    TournamentSettingsChanged = "tournament.settings_changed",
    TournamentTranslationChanged = "tournament.translation_changed",
    TournamentPublished = "tournament.published",
    TournamentUnpublished = "tournament.unpublished",
    TournamentCheckInOpened = "tournament.check_in_opened",
    TournamentCheckInClosed = "tournament.check_in_closed",
    TournamentStarted = "tournament.started",
    TournamentStartUndone = "tournament.start_undone",
    TournamentDeleted = "tournament.deleted",
    StageCheckInOpened = "stage.check_in_opened",
    StageStarted = "stage.started",
    StageStartUndone = "stage.start_undone",
    StageTieDecided = "stage.tie_decided",
    TeamDrawn = "team.drawn",
    TeamFormationChanged = "team.formation_changed",
    TeamRosterChanged = "team.roster_changed",
    TeamSubstituted = "team.substituted",
    TeamPlayerRemoved = "team.player_removed",
    TeamPlayerLeft = "team.player_left",
    TeamMerged = "team.merged",
    TeamShorthandedKept = "team.shorthanded_kept",
    TeamSeedingChanged = "team.seeding_changed",
    TeamWithdrew = "team.withdrew",
    ParticipantRegistered = "participant.registered",
    ParticipantUnregistered = "participant.unregistered",
    ParticipantAdded = "participant.added",
    ParticipantRemoved = "participant.removed",
    ParticipantCheckedIn = "participant.checked_in",
    ParticipantCheckInUndone = "participant.check_in_undone",
    ParticipantWithdrew = "participant.withdrew",
    ParticipantReserveJoined = "participant.reserve_joined",
    ParticipantReserveAdded = "participant.reserve_added",
    ParticipantReserveLeft = "participant.reserve_left",
    MatchGameEntered = "match.game_entered",
    MatchGameCorrected = "match.game_corrected",
    MatchGameReplayed = "match.game_replayed",
    MatchResultSet = "match.result_set",
    MatchVetoUndone = "match.veto_undone",
    MatchScreenshotRemoved = "match.screenshot_removed",
    AdminImpersonationStarted = "admin.impersonation_started",
    AdminImpersonationEnded = "admin.impersonation_ended",
    FeedbackDeleted = "feedback.deleted",
    ScannerUnbanned = "scanner.unbanned",
}

/// Domínios cujos eventos não são de uma comunidade: a conta (a própria
/// pessoa e o superadmin veem) e a administração (só o superadmin).
pub const UNSCOPED_DOMAINS: [&str; 4] = ["account", "admin", "feedback", "scanner"];

impl Action {
    /// A ação do código, se ele está no catálogo.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|a| a.code() == code)
    }

    /// O domínio (`member` em `member.role_changed`).
    pub fn domain(self) -> &'static str {
        self.code().split_once('.').map_or("", |(domain, _)| domain)
    }

    /// Evento de conta: só nele entram IP e navegador.
    pub fn is_account(self) -> bool {
        self.domain() == "account"
    }

    /// Fora de uma comunidade (`UNSCOPED_DOMAINS`).
    pub fn is_unscoped(self) -> bool {
        UNSCOPED_DOMAINS.contains(&self.domain())
    }

    /// `true` se `domain` é o domínio de alguma ação.
    pub fn is_domain(domain: &str) -> bool {
        Self::ALL.iter().any(|a| a.domain() == domain)
    }
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_domain_dot_action_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for action in Action::ALL {
            let code = action.code();
            assert!(seen.insert(code), "{code} repetido");
            let (domain, verb) = code.split_once('.').expect(code);
            assert!(!domain.is_empty() && !verb.is_empty(), "{code}");
            assert!(
                code.chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_' || c == '.'),
                "{code}"
            );
            assert_eq!(Action::from_code(code), Some(*action));
            assert_eq!(
                serde_json::to_value(action).unwrap(),
                serde_json::json!(code)
            );
        }
        assert_eq!(Action::from_code("member"), None);
        assert!(Action::is_domain("tournament"));
        assert!(!Action::is_domain("tournament.created"));
        assert!(Action::AccountSignedIn.is_account() && Action::ScannerUnbanned.is_unscoped());
        assert!(!Action::MemberRoleChanged.is_unscoped());
    }
}
