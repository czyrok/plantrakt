ALTER TABLE `activation_schema` RENAME COLUMN `last_trigger` TO `last_triggering`;--> statement-breakpoint
ALTER TABLE `devices` ADD `last_triggering` datetime;