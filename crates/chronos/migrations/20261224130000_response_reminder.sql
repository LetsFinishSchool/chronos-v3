-- Erinnerung an offene Rückmeldungen (F-005, #507): Je Termin, Stufe und Beginn höchstens eine
-- Zeile. Sie ist zugleich der Merker „schon erinnert“ und die Sperre gegen doppelte Läufe
-- mehrerer Worker (`INSERT … ON CONFLICT DO NOTHING`).
--
-- `starts_at` ist der Beginn, für den erinnert wurde: Wird der Termin verschoben, passt die
-- Zeile nicht mehr und die Stufen laufen für den neuen Beginn erneut. `skipped` markiert eine
-- Stufe, die übergangen wurde (der Termin war schon näher als diese Stufe); sie wird vermerkt,
-- damit sie nicht nachträglich kommt.

CREATE TABLE response_reminder (
    appointment_id uuid NOT NULL REFERENCES appointment (id),
    stage text NOT NULL CONSTRAINT response_reminder_stage CHECK (stage IN ('week', 'days3')),
    starts_at timestamptz NOT NULL,
    run_at timestamptz NOT NULL DEFAULT now(),
    skipped boolean NOT NULL DEFAULT false,
    CONSTRAINT response_reminder_key UNIQUE (appointment_id, stage, starts_at)
);

REVOKE UPDATE ON response_reminder FROM chronos_app;
