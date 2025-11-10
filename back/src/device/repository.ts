import { Inject, Injectable } from '@nestjs/common';
import { and, eq } from 'drizzle-orm';
import { Device, NewDevice } from './schema';
import { DATABASE_CLIENT_CONNECTION_TAG } from 'src/root/database/constants';
import { DatabaseClientConnection } from 'src/root/database/type';
import { devices } from 'src/root/database/schema';

@Injectable()
export class DeviceRepository {
  @Inject(DATABASE_CLIENT_CONNECTION_TAG)
  private readonly databaseClientConnection: DatabaseClientConnection;

  public async findDevicesByUserUuid(userUuid: string): Promise<Array<Device>> {
    const userDevices: Array<Device> =
      await this.databaseClientConnection.client.query.devices.findMany({
        where: eq(devices.userUuid, userUuid),
      });

    return userDevices;
  }

  public async isDeviceExist(deviceUuid: string): Promise<boolean> {
    const device: Device | undefined = await this.findDeviceByUuid(deviceUuid);

    if (!device) return false;

    return true;
  }

  public async findDeviceByUuid(
    deviceUuid: string,
  ): Promise<Device | undefined> {
    const userDevice: Device | undefined =
      await this.databaseClientConnection.client.query.devices.findFirst({
        where: and(eq(devices.uuid, deviceUuid)),
      });

    return userDevice;
  }

  public async isUserDeviceExist(
    userUuid: string,
    deviceUuid: string,
  ): Promise<boolean> {
    const userDevice: Device | undefined = await this.findUserDeviceByUuid(
      userUuid,
      deviceUuid,
    );

    if (!userDevice) return false;

    return true;
  }

  public async findUserDeviceByUuid(
    userUuid: string,
    deviceUuid: string,
  ): Promise<Device | undefined> {
    const userDevice: Device | undefined =
      await this.databaseClientConnection.client.query.devices.findFirst({
        where: and(
          eq(devices.userUuid, userUuid),
          eq(devices.uuid, deviceUuid),
        ),
      });

    return userDevice;
  }

  public async insertDevice(newDevice: NewDevice): Promise<void> {
    await this.databaseClientConnection.client
      .insert(devices)
      .values(newDevice);
  }

  public async updateDevice(device: Device): Promise<void> {
    await this.databaseClientConnection.client
      .update(devices)
      .set(device)
      .where(eq(devices.uuid, device.uuid));
  }

  public async deleteDevice(device: Device): Promise<void> {
    await this.databaseClientConnection.client
      .delete(devices)
      .where(eq(devices.uuid, device.uuid));
  }
}
