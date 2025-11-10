import { createInsertSchema, createSelectSchema } from 'drizzle-zod';
import { users } from 'src/root/database/schema';
import { z } from 'zod';

export const User = createSelectSchema(users).partial({
  password: true,
});

export type User = z.infer<typeof User>;

export const NewUser = createInsertSchema(users);

export type NewUser = z.infer<typeof NewUser>;

export const UserCredentialsInput = z.object({
  username: z.string().min(3),
  password: z.string().min(3),
});
export type UserCredentialsInput = z.infer<typeof UserCredentialsInput>;

export const UserLoginResult = z.object({
  token: z.string(),
});

export type UserLoginResult = z.infer<typeof UserLoginResult>;
