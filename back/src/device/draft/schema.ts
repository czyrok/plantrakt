import { createInsertSchema, createSelectSchema } from 'drizzle-zod';
import { deviceDrafts } from 'src/root/database/schema';
import { z } from 'zod';

export const DeviceDraft = createSelectSchema(deviceDrafts);

export type DeviceDraft = z.infer<typeof DeviceDraft>;

export const DeviceDraftWithDevice = createSelectSchema(deviceDrafts).extend({
  deviceUuid: DeviceDraft.shape.deviceUuid.unwrap(),
});

export type DeviceDraftWithDevice = z.infer<typeof DeviceDraftWithDevice>;

export const NewDeviceDraft = createInsertSchema(deviceDrafts);

export type NewDeviceDraft = z.infer<typeof NewDeviceDraft>;

export const NewDeviceDraftResult = NewDeviceDraft.pick({
  code: true,
});

export type NewDeviceDraftResult = z.infer<typeof NewDeviceDraftResult>;
