ALTER TABLE `device_drafts` DROP FOREIGN KEY `device_drafts_device_uuid_devices_uuid_fk`;
--> statement-breakpoint
ALTER TABLE `device_sensor_data` DROP FOREIGN KEY `device_sensor_data_device_uuid_devices_uuid_fk`;
--> statement-breakpoint
ALTER TABLE `device_drafts` ADD CONSTRAINT `device_drafts_device_uuid_devices_uuid_fk` FOREIGN KEY (`device_uuid`) REFERENCES `devices`(`uuid`) ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE `device_sensor_data` ADD CONSTRAINT `device_sensor_data_device_uuid_devices_uuid_fk` FOREIGN KEY (`device_uuid`) REFERENCES `devices`(`uuid`) ON DELETE cascade ON UPDATE no action;