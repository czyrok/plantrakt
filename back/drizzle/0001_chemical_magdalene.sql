ALTER TABLE `device_drafts` ADD `user_uuid` varchar(36) NOT NULL;--> statement-breakpoint
ALTER TABLE `devices` ADD `user_uuid` varchar(36) NOT NULL;--> statement-breakpoint
ALTER TABLE `device_drafts` ADD CONSTRAINT `device_drafts_user_uuid_users_uuid_fk` FOREIGN KEY (`user_uuid`) REFERENCES `users`(`uuid`) ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE `devices` ADD CONSTRAINT `devices_user_uuid_users_uuid_fk` FOREIGN KEY (`user_uuid`) REFERENCES `users`(`uuid`) ON DELETE no action ON UPDATE no action;