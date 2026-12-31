//! This test decodes resources, and checks that nothing is lost when encoding them again.

use rscord_api_types::v10::{
    audit_log::{ApiAuditLog, AuditLogEvent},
    auto_moderation::ApiAutoModerationRule,
    lobby::ApiLobby,
    scheduled_event::ApiGuildScheduledEvent,
    soundboard::ApiSoundboardSound,
    stage_instance::ApiStageInstance,
    subscription::{ApiSubscription, SubscriptionStatus},
    template::ApiGuildTemplate,
    voice::ApiVoiceState,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// Every field of `sent` must be in `encoded`, which can have more null fields.
fn assert_kept(path: &str, sent: &Value, encoded: &Value) {
    match (sent, encoded) {
        (Value::Object(sent), Value::Object(encoded)) => {
            for (key, value) in sent {
                let path = format!("{path}.{key}");
                let encoded = encoded.get(key).unwrap_or(&Value::Null);
                assert_kept(&path, value, encoded);
            }
        }
        (Value::Array(sent), Value::Array(encoded)) => {
            assert_eq!(sent.len(), encoded.len(), "{path}");
            for (sent, encoded) in sent.iter().zip(encoded) {
                assert_kept(path, sent, encoded);
            }
        }
        // The placeholder IDs of the templates are numbers, but IDs are always encoded as strings.
        (Value::Number(sent), Value::String(encoded)) => {
            assert_eq!(&sent.to_string(), encoded, "{path}");
        }
        _ => assert_eq!(sent, encoded, "{path}"),
    }
}

fn check<T: Serialize + DeserializeOwned>(sample: Value) -> T {
    let decoded: T = serde_json::from_str(&sample.to_string()).unwrap();
    assert_kept("", &sample, &serde_json::to_value(&decoded).unwrap());
    decoded
}

fn user() -> Value {
    json!({
        "id": "5", "username": "user", "avatar": null, "discriminator": "0", "global_name": null
    })
}

fn scheduled_event() -> Value {
    json!({
        "id": "1", "guild_id": "2", "channel_id": null, "creator_id": "5", "name": "Event",
        "description": "Every week", "scheduled_start_time": "2026-01-01T00:00:00Z",
        "scheduled_end_time": "2026-01-01T01:00:00Z", "privacy_level": 2, "status": 1,
        "entity_type": 3, "entity_id": null, "entity_metadata": { "location": "Here" },
        "creator": user(), "user_count": 3, "image": null,
        "recurrence_rule": {
            "start": "2026-01-01T00:00:00Z", "end": null, "frequency": 2, "interval": 1,
            "by_weekday": [2], "by_n_weekday": null, "by_month": null, "by_month_day": null,
            "by_year_day": null, "count": null
        },
        "guild_scheduled_event_exceptions": []
    })
}

fn auto_moderation_rule() -> Value {
    json!({
        "id": "1", "guild_id": "2", "name": "Rule", "creator_id": "5", "event_type": 1,
        "trigger_type": 1,
        "trigger_metadata": { "keyword_filter": ["cat*"], "regex_patterns": ["^dog$"] },
        "actions": [
            { "type": 1, "metadata": { "custom_message": "No" } },
            { "type": 2, "metadata": { "channel_id": "3" } },
            { "type": 3, "metadata": { "duration_seconds": 60 } }
        ],
        "enabled": true, "exempt_roles": ["4"], "exempt_channels": []
    })
}

#[test]
fn scheduled_event_and_auto_moderation() {
    check::<ApiGuildScheduledEvent>(scheduled_event());
    check::<ApiAutoModerationRule>(auto_moderation_rule());
}

#[test]
fn audit_log() {
    let log: ApiAuditLog = check(json!({
        "application_commands": [],
        "audit_log_entries": [
            {
                "id": "1", "target_id": "2", "user_id": "5", "action_type": 25,
                "changes": [{ "key": "$add", "new_value": [{ "id": "4", "name": "role" }] }],
                "reason": "because"
            },
            {
                "id": "3", "target_id": null, "user_id": null, "action_type": 73,
                "options": { "channel_id": "3", "count": "12" }
            }
        ],
        "auto_moderation_rules": [auto_moderation_rule()],
        "guild_scheduled_events": [scheduled_event()],
        "integrations": [{
            "id": "1", "name": "Name", "type": "twitch",
            "account": { "id": "2", "name": "account" }, "application_id": "3"
        }],
        "threads": [{ "id": "1", "type": 11, "guild_id": "2" }],
        "users": [user()],
        "webhooks": []
    }));
    assert_eq!(
        log.audit_log_entries[0].action_type,
        AuditLogEvent::MemberRoleUpdate
    );
}

#[test]
fn voice_state_stage_instance_and_soundboard_sound() {
    // Without `guild_id`, `self_video` and `member`, like in the documentation.
    let state: ApiVoiceState = check(json!({
        "channel_id": "1", "user_id": "5", "session_id": "session", "deaf": false, "mute": false,
        "self_deaf": false, "self_mute": true, "suppress": false,
        "request_to_speak_timestamp": null
    }));
    assert!(!state.self_video);

    check::<ApiStageInstance>(json!({
        "id": "1", "guild_id": "2", "channel_id": "3", "topic": "Topic", "privacy_level": 2,
        "discoverable_disabled": false, "guild_scheduled_event_id": null
    }));
    check::<ApiSoundboardSound>(json!({
        "name": "Yay", "sound_id": "1", "volume": 0.5, "emoji_id": null, "emoji_name": "a",
        "guild_id": "2", "available": true, "user": user()
    }));
}

#[test]
fn lobby_and_subscription() {
    check::<ApiLobby>(json!({
        "id": "1", "application_id": "2", "metadata": { "topic": "text" },
        "members": [{ "id": "5", "metadata": null, "flags": 1 }]
    }));
    let subscription: ApiSubscription = check(json!({
        "id": "1", "user_id": "5", "sku_ids": ["2"], "entitlement_ids": [],
        "renewal_sku_ids": null, "current_period_start": "2026-01-01T00:00:00Z",
        "current_period_end": "2026-02-01T00:00:00Z", "status": 2, "canceled_at": null
    }));
    assert_eq!(subscription.status, SubscriptionStatus::Ending);
}

#[test]
fn guild_template_has_integer_placeholder_ids() {
    check::<ApiGuildTemplate>(json!({
        "code": "code", "name": "Template", "description": "", "usage_count": 1,
        "creator_id": "5", "creator": user(), "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z", "source_guild_id": "2",
        "serialized_source_guild": {
            "name": "Guild", "description": null, "verification_level": 0,
            "default_message_notifications": 0, "explicit_content_filter": 0,
            "preferred_locale": "en-US", "afk_timeout": 300,
            "roles": [{
                "id": 0, "name": "@everyone", "permissions": 104324689, "color": 0,
                "hoist": false, "mentionable": false
            }],
            "channels": [{
                "id": 1, "type": 0, "name": "general", "position": 1, "topic": null,
                "bitrate": 64000, "user_limit": 0, "nsfw": false, "rate_limit_per_user": 0,
                "parent_id": null, "permission_overwrites": []
            }],
            "afk_channel_id": null, "system_channel_id": 1, "system_channel_flags": 0,
            "icon_hash": null
        },
        "is_dirty": null
    }));
}
