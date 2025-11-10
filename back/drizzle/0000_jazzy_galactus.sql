CREATE TABLE `activation_schema` (
	`uuid` varchar(36) NOT NULL,
	`name` varchar(100) NOT NULL,
	`is_activate` boolean NOT NULL DEFAULT true,
	`last_trigger` datetime,
	`device_uuid` varchar(36) NOT NULL,
	CONSTRAINT `activation_schema_device_uuid_uuid_pk` PRIMARY KEY(`device_uuid`,`uuid`)
);
--> statement-breakpoint
CREATE TABLE `activation_schema_thresholds` (
	`uuid` varchar(36) NOT NULL,
	`min` float NOT NULL,
	`max` float NOT NULL,
	`data_type_uuid` varchar(36) NOT NULL,
	`device_uuid` varchar(36) NOT NULL,
	`activation_schema_uuid` varchar(36) NOT NULL,
	CONSTRAINT `activation_schema_thresholds_pk` PRIMARY KEY(`device_uuid`,`activation_schema_uuid`,`uuid`)
);
--> statement-breakpoint
CREATE TABLE `data_types` (
	`uuid` varchar(36) NOT NULL,
	`name` varchar(50) NOT NULL,
	`value_type` enum('PERCENT','POSITIVE') NOT NULL,
	`value_min` float NOT NULL,
	`value_max` float NOT NULL,
	CONSTRAINT `data_types_uuid` PRIMARY KEY(`uuid`)
);
--> statement-breakpoint
CREATE TABLE `device_drafts` (
	`uuid` varchar(36) NOT NULL,
	`code` varchar(6) NOT NULL,
	`device_uuid` varchar(36),
	CONSTRAINT `device_drafts_uuid` PRIMARY KEY(`uuid`)
);
--> statement-breakpoint
CREATE TABLE `device_sensor_data` (
	`uuid` varchar(36) NOT NULL,
	`value` float NOT NULL,
	`date` datetime NOT NULL,
	`data_type_uuid` varchar(36) NOT NULL,
	`device_uuid` varchar(36) NOT NULL,
	CONSTRAINT `device_sensor_data_device_uuid_uuid_pk` PRIMARY KEY(`device_uuid`,`uuid`)
);
--> statement-breakpoint
CREATE TABLE `devices` (
	`uuid` varchar(36) NOT NULL,
	`name` varchar(100) NOT NULL,
	`is_activate` boolean NOT NULL DEFAULT true,
	CONSTRAINT `devices_uuid` PRIMARY KEY(`uuid`)
);
--> statement-breakpoint
CREATE TABLE `users` (
	`uuid` varchar(36) NOT NULL,
	`username` varchar(100) NOT NULL,
	`password` varchar(255) NOT NULL,
	CONSTRAINT `users_uuid` PRIMARY KEY(`uuid`),
	CONSTRAINT `users_username_unique` UNIQUE(`username`)
);
--> statement-breakpoint
ALTER TABLE `activation_schema` ADD CONSTRAINT `activation_schema_device_uuid_devices_uuid_fk` FOREIGN KEY (`device_uuid`) REFERENCES `devices`(`uuid`) ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE `activation_schema_thresholds` ADD CONSTRAINT `activation_schema_thresholds_data_type_uuid_data_types_uuid_fk` FOREIGN KEY (`data_type_uuid`) REFERENCES `data_types`(`uuid`) ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE `activation_schema_thresholds` ADD CONSTRAINT `activation_schema_thresholds_activation_schema_fk1` FOREIGN KEY (`device_uuid`,`activation_schema_uuid`) REFERENCES `activation_schema`(`device_uuid`,`uuid`) ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE `device_drafts` ADD CONSTRAINT `device_drafts_device_uuid_devices_uuid_fk` FOREIGN KEY (`device_uuid`) REFERENCES `devices`(`uuid`) ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE `device_sensor_data` ADD CONSTRAINT `device_sensor_data_data_type_uuid_data_types_uuid_fk` FOREIGN KEY (`data_type_uuid`) REFERENCES `data_types`(`uuid`) ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE `device_sensor_data` ADD CONSTRAINT `device_sensor_data_device_uuid_devices_uuid_fk` FOREIGN KEY (`device_uuid`) REFERENCES `devices`(`uuid`) ON DELETE no action ON UPDATE no action;