import { z } from 'zod';

export const DeviceTokenInput = z.object({
  token: z.string(),
});

export type DeviceTokenInput = z.infer<typeof DeviceTokenInput>;
