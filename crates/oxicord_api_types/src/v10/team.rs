//! Team types.

use oxicord_macros::{discord_enum, discord_str_enum, discord_type};
use oxicord_snowflake::{TeamId, UserId};

use crate::v10::user::ApiUser;

/// A team, a group of developers who share the ownership of applications.
///
/// See <https://docs.discord.com/developers/topics/teams#data-models-team-object>
#[discord_type]
pub struct ApiTeam {
    /// Hash of the image of the team's icon.
    #[nullable]
    pub icon: Option<String>,
    /// Unique ID of the team.
    pub id: TeamId,
    /// Members of the team.
    pub members: Vec<ApiTeamMember>,
    /// Name of the team.
    pub name: String,
    /// User ID of the current team owner.
    pub owner_user_id: UserId,
}

/// A member of a team.
///
/// See <https://docs.discord.com/developers/topics/teams#data-models-team-member-object>
#[discord_type]
pub struct ApiTeamMember {
    /// User's [membership state](https://docs.discord.com/developers/topics/teams#data-models-membership-state-enum) on the team.
    pub membership_state: TeamMembershipState,
    /// ID of the parent team of which they are a member.
    pub team_id: TeamId,
    /// Avatar, discriminator, ID, and username of the user.
    pub user: ApiUser,
    /// Role of the team member.
    ///
    /// The owner of the team has no role here (an empty string is received).
    pub role: TeamMemberRole,
}

/// Whether a user accepted to join a team.
///
/// See <https://docs.discord.com/developers/topics/teams#data-models-membership-state-enum>
#[discord_enum(u8)]
pub enum TeamMembershipState {
    Invited = 1,
    Accepted = 2,
}

/// The role of a member of a team.
///
/// See <https://docs.discord.com/developers/topics/teams#team-member-roles-team-member-role-types>
#[discord_str_enum]
pub enum TeamMemberRole {
    /// Admins have similar access as owners, except they cannot take destructive actions on the team or team-owned apps.
    Admin,
    /// Developers can access information about team-owned apps, like the client secret or public key. They can also take limited actions on team-owned apps, like configuring interaction endpoints or resetting the bot token. Members with the Developer role *cannot* manage the team or its members, or take destructive actions on team-owned apps.
    Developer,
    /// Read-only members can access information about a team and any team-owned apps. Some examples include getting the IDs of applications and exporting payout records. Members can also invite bots associated with team-owned apps that are marked private.
    ReadOnly,
}
