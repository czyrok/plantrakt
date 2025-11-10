import { z } from 'zod';

export const ProcessEnvs = z.object({
  APP_PORT: z.string().pipe(z.coerce.number()),
  DATABASE_HOST: z.string(),
  DATABASE_PORT: z.string().pipe(z.coerce.number()),
  DATABASE_NAME: z.string(),
  DATABASE_USER: z.string(),
  DATABASE_PASSWORD: z.string(),
  AUTH_JWT_SECRET: z.string(),
  AUTH_JWT_EXPIRATION_IN_MINUTES: z.string().pipe(z.coerce.number()),
  DEVICE_JWT_SECRET: z.string().pipe(z.coerce.number()),
});

export type ProcessEnvs = z.infer<typeof ProcessEnvs>;
