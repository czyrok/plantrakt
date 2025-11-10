import { NestFactory } from '@nestjs/core';
import { migrate } from 'drizzle-orm/mysql2/migrator';
import * as drizzleConfig from '../drizzle.json';
import { RootModule } from './root/module';
import { RootToolLoggerService } from './root/tool/logger_service';
import { DatabaseClientConnection } from './root/database/type';
import { DATABASE_CLIENT_CONNECTION_TAG } from './root/database/constants';

async function bootstrap() {
  const app = await NestFactory.createApplicationContext(RootModule);

  const databaseClientConnection: DatabaseClientConnection = app.get(
    DATABASE_CLIENT_CONNECTION_TAG,
  );
  const rootToolLoggerService: RootToolLoggerService = await app.resolve(
    RootToolLoggerService,
  );

  await migrate(databaseClientConnection.client, {
    migrationsFolder: drizzleConfig.out,
  });

  rootToolLoggerService.log('All migrations applied', 'Migrator');

  await databaseClientConnection.connection.end();

  process.exit();
}

bootstrap();
