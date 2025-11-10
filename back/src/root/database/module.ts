import { Inject, Module, OnApplicationShutdown } from '@nestjs/common';
import { ConfigModule, ConfigService } from '@nestjs/config';
import { Connection, createConnection } from 'mysql2/promise';
import { MySql2Database, drizzle } from 'drizzle-orm/mysql2';
import { ProcessEnvs } from '../schema/process_envs';
import * as DATABASE_SCHEMA from './schema';
import { DatabaseClientConnection } from './type';
import { DATABASE_CLIENT_CONNECTION_TAG } from './constants';

@Module({
  imports: [ConfigModule],
  providers: [
    {
      provide: DATABASE_CLIENT_CONNECTION_TAG,
      useFactory: async (configService: ConfigService<ProcessEnvs>) => {
        const databaseConnection: Connection = await createConnection({
          host: configService.get('DATABASE_HOST'),
          port: configService.get('DATABASE_PORT'),
          database: configService.get('DATABASE_NAME'),
          user: configService.get('DATABASE_USER'),
          password: configService.get('DATABASE_PASSWORD'),
          multipleStatements: true,
        });

        const drizzleDatabaseClient: MySql2Database<typeof DATABASE_SCHEMA> =
          drizzle(databaseConnection, {
            mode: 'default',
            schema: DATABASE_SCHEMA,
          });

        const databaseClientConnection: DatabaseClientConnection = {
          client: drizzleDatabaseClient,
          connection: databaseConnection,
        };

        return databaseClientConnection;
      },
      inject: [ConfigService],
    },
  ],
  controllers: [],
  exports: [
    {
      provide: DATABASE_CLIENT_CONNECTION_TAG,
      useExisting: true,
    },
  ],
})
export class RootDatabaseModule implements OnApplicationShutdown {
  @Inject(DATABASE_CLIENT_CONNECTION_TAG)
  private readonly databaseClientConnection: DatabaseClientConnection;

  async onApplicationShutdown(): Promise<void> {
    await this.databaseClientConnection.connection.end();
  }
}
