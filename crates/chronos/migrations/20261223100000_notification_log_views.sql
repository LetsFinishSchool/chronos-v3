-- Auswertung des Zustellprotokolls per SQL für den Betreiber (#333). Nur lesen: `chronos_app`
-- bekommt SELECT über die Default-Privilegien aus der Grundlage-Migration, die Schreibrechte
-- entzieht der letzte Befehl. Bewusst ohne `params`, Adressen und Abo-Schlüssel; `last_error`
-- ist vom Aufrufer bereinigt (siehe `chronos_domain::notifications`).

CREATE VIEW notification_log AS
SELECT
    n.id AS notification_id,
    o.event AS event_name,
    o.created_at AS event_created_at,
    n.trigger_actor AS trigger_actor_id,
    t.kind AS trigger_actor_kind,
    n.recipient,
    n.channel,
    n.status,
    n.attempts,
    n.last_error,
    n.created_at,
    n.sent_at,
    n.correlation_id,
    n.fallback_of
FROM notification n
JOIN outbox o ON o.id = n.event_id
JOIN person t ON t.id = n.trigger_actor;

-- Kalendertag nach UTC, damit die Auswertung nicht von der Sitzungszeitzone abhängt.
-- Offene Zeilen (`pending`, `sending`) zählen nicht; die Quote ist ohne Versuch NULL.
CREATE VIEW notification_delivery_rate AS
SELECT
    channel,
    (created_at AT TIME ZONE 'UTC')::date AS day,
    count(*) FILTER (WHERE status = 'sent') AS sent,
    count(*) FILTER (WHERE status = 'failed') AS failed,
    count(*) FILTER (WHERE status = 'skipped') AS skipped,
    count(*) FILTER (WHERE status = 'sent')::numeric
        / NULLIF(count(*) FILTER (WHERE status IN ('sent', 'failed')), 0) AS delivery_rate
FROM notification
GROUP BY channel, (created_at AT TIME ZONE 'UTC')::date;

-- Die Default-Privilegien vergeben auch Schreibrechte auf Sichten; hier bleibt nur SELECT.
REVOKE INSERT, UPDATE, DELETE ON notification_log, notification_delivery_rate FROM chronos_app;
