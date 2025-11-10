import { Inject, Injectable } from '@nestjs/common';
import { NewDeviceSensorData } from './schema';
import { DATABASE_CLIENT_CONNECTION_TAG } from 'src/root/database/constants';
import { DatabaseClientConnection } from 'src/root/database/type';
import { deviceSensorData } from 'src/root/database/schema';

@Injectable()
export class DeviceSensorDataRepository {
  @Inject(DATABASE_CLIENT_CONNECTION_TAG)
  private readonly databaseClientConnection: DatabaseClientConnection;

  public async insertDeviceSensorData(
    newDeviceSensorData: NewDeviceSensorData,
  ): Promise<void> {
    await this.databaseClientConnection.client
      .insert(deviceSensorData)
      .values(newDeviceSensorData);
  }
}
