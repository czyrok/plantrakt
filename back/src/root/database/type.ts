import { MySql2Database } from 'drizzle-orm/mysql2';
import * as DATABASE_SCHEMA from './schema';
import { Connection } from 'mysql2/promise';

export type DatabaseClient = MySql2Database<typeof DATABASE_SCHEMA>;

export type DatabaseClientConnection = {
  client: DatabaseClient;
  connection: Connection;
};
