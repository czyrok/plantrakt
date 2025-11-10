import { Inject, Injectable } from '@nestjs/common';
import { DATABASE_CLIENT_CONNECTION_TAG } from 'src/root/database/constants';
import { DatabaseClientConnection } from 'src/root/database/type';
import { DataType, DataTypeWithDeviceSensorData, NewDataType } from './schema';
import { dataTypes, deviceSensorData } from 'src/root/database/schema';
import { desc, eq, inArray } from 'drizzle-orm';

@Injectable()
export class DataTypeRepository {
  @Inject(DATABASE_CLIENT_CONNECTION_TAG)
  private readonly databaseClientConnection: DatabaseClientConnection;

  public async findDataTypesByUuids(
    dataTypeUuids: Array<string>,
  ): Promise<Array<DataType>> {
    const savedDataTypes: Array<DataType> =
      await this.databaseClientConnection.client.query.dataTypes.findMany({
        where: inArray(dataTypes.uuid, dataTypeUuids),
      });

    return savedDataTypes;
  }

  public async findDataTypesWithDeviceSensorData(
    deviceUuid: string,
    deviceSensorDatalimit?: number,
  ): Promise<Array<DataTypeWithDeviceSensorData>> {
    const datatypesWithDeviceSensorData: Array<DataTypeWithDeviceSensorData> =
      await this.databaseClientConnection.client.query.dataTypes.findMany({
        with: {
          deviceSensorData: {
            where: eq(deviceSensorData.deviceUuid, deviceUuid),
            limit: deviceSensorDatalimit,
            orderBy: desc(deviceSensorData.date),
          },
        },
      });

    return datatypesWithDeviceSensorData;
  }

  public async insertDataType(newDataType: NewDataType): Promise<void> {
    await this.databaseClientConnection.client
      .insert(dataTypes)
      .values(newDataType);
  }
}
