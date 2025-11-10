ALTER TABLE `data_types` ADD `type` enum('TEMPERATURE','GROUND_HUMIDITY','LUMINOSITY') NOT NULL;--> statement-breakpoint
ALTER TABLE `data_types` DROP COLUMN `name`;