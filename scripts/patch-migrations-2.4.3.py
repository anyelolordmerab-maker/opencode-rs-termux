#!/usr/bin/env python3
"""Append an idempotent 2.4.3 migration for existing databases.

Fresh databases get the tables from BOOTSTRAP_SQL; this migration upgrades
databases created by the 2.0.24 donor.

Usage: patch-migrations-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

MIGRATION = """    Migration {
        id: "20261205000000_opencode_243_tables",
        foreign_keys: true,
        body: MigrationBody::Statements(&[
            "CREATE TABLE IF NOT EXISTS `automation` ( `id` text PRIMARY KEY, `project_id` text NOT NULL, `session_id` text, `directory` text NOT NULL, `name` text NOT NULL, `trigger` text NOT NULL, `tz` text NOT NULL, `action` text NOT NULL, `status` text DEFAULT 'active' NOT NULL, `next_due_at` integer, `expires_at` integer, `run_count` integer DEFAULT 0 NOT NULL, `failures` integer DEFAULT 0 NOT NULL, `last_run_at` integer, `last_message_id` text, `last_outcome` text, `last_output` text, `retry_at` integer, `state` text, `event_position` text, `time_created` integer NOT NULL, `time_updated` integer NOT NULL );",
            "CREATE TABLE IF NOT EXISTS `job` ( `notification_id` text PRIMARY KEY, `id` text NOT NULL, `session_id` text NOT NULL, `child_session_id` text, `kind` text NOT NULL, `title` text, `status` text NOT NULL, `output` text, `error` text, `recovery` text NOT NULL, `time_created` integer NOT NULL, `time_updated` integer NOT NULL );",
            "CREATE TABLE IF NOT EXISTS `machine` ( `id` text PRIMARY KEY, `key` text, `time_created` integer NOT NULL );",
            "CREATE TABLE IF NOT EXISTS `blob_ref` ( `session_id` text NOT NULL, `message_id` text NOT NULL, `hash` text NOT NULL, `seq` integer NOT NULL, CONSTRAINT `blob_ref_pk` PRIMARY KEY(`session_id`, `message_id`, `hash`), CONSTRAINT `fk_blob_ref_session_id_session_v2_id_fk` FOREIGN KEY (`session_id`) REFERENCES `session_v2`(`id`) ON DELETE CASCADE, CONSTRAINT `fk_blob_ref_hash_blob_hash_fk` FOREIGN KEY (`hash`) REFERENCES `blob`(`hash`) ON DELETE CASCADE );",
            "CREATE TABLE IF NOT EXISTS `blob` ( `hash` text PRIMARY KEY, `mime` text NOT NULL, `bytes` integer NOT NULL, `width` integer, `height` integer, `data` blob NOT NULL, `time_created` integer NOT NULL );",
            "CREATE TABLE IF NOT EXISTS `session_part` ( `message_id` text NOT NULL, `session_id` text NOT NULL, `ordinal` integer NOT NULL, `type` text NOT NULL, `call_id` text, `time_created` integer NOT NULL, `time_updated` integer NOT NULL, `data` text NOT NULL, CONSTRAINT `session_part_pk` PRIMARY KEY(`message_id`, `ordinal`), CONSTRAINT `fk_session_part_message_id_session_message_id_fk` FOREIGN KEY (`message_id`) REFERENCES `session_message`(`id`) ON DELETE CASCADE, CONSTRAINT `fk_session_part_session_id_session_v2_id_fk` FOREIGN KEY (`session_id`) REFERENCES `session_v2`(`id`) ON DELETE CASCADE );",
            "CREATE TABLE IF NOT EXISTS `space` ( `space` text NOT NULL, `key` text NOT NULL, `value` text, `revision` integer NOT NULL, CONSTRAINT `space_pk` PRIMARY KEY(`space`, `key`) );",
        ]),
    },
"""

ID = "    \"20261205000000_opencode_243_tables\",\n"


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-migrations-2.4.3.py <donor-root>")
    root = Path(sys.argv[1])
    target = root / "crates/oc-core/src/database/migrations.rs"
    text = target.read_text()
    if "20261205000000_opencode_243_tables" not in text:
        marker = "pub static MIGRATIONS: &[Migration] = &[\n"
        assert marker in text
        text = text.replace(marker, marker + MIGRATION, 1)
        target.write_text(text)

    bootstrap = root / "crates/oc-core/src/database/bootstrap.rs"
    text = bootstrap.read_text()
    if "20261205000000_opencode_243_tables" not in text:
        marker = "pub const MIGRATION_IDS: [&str; 48] = [\n"
        assert marker in text
        text = text.replace(marker, "pub const MIGRATION_IDS: [&str; 49] = [\n" + ID, 1)
        bootstrap.write_text(text)
    print("migrations: 2.4.3 upgrade migration registered")


if __name__ == "__main__":
    main()
