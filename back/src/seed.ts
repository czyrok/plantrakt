import { NestFactory } from '@nestjs/core';
import { RootModule } from './root/module';
import { RootToolLoggerService } from './root/tool/logger_service';
import { DatabaseClientConnection } from './root/database/type';
import { DATABASE_CLIENT_CONNECTION_TAG } from './root/database/constants';
import { DataTypeService } from './data_type/service';

async function bootstrap() {
  const app = await NestFactory.createApplicationContext(RootModule);

  const databaseClientConnection: DatabaseClientConnection = app.get(
    DATABASE_CLIENT_CONNECTION_TAG,
  );
  const rootToolLoggerService: RootToolLoggerService = await app.resolve(
    RootToolLoggerService,
  );
  const dataTypeService: DataTypeService = await app.get(DataTypeService);

  const defaultDataTypeUuidsAlreadyInDatabase =
    await dataTypeService.getDefaultDataTypeUuidsAlreadyInDatabase();

  await dataTypeService.seedDatabaseWithDefaultDataTypes(
    defaultDataTypeUuidsAlreadyInDatabase,
  );

  // TODOD il manque pour gérer la mise à jour des entrées qui sont déjà en base

  rootToolLoggerService.log('Database seeded', 'Seeder');

  await databaseClientConnection.connection.end();

  process.exit();
}

bootstrap();
