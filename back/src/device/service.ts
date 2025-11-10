import { Inject, Injectable, NotFoundException } from '@nestjs/common';
import { DeviceDraft } from './draft/schema';
import {
  Device,
  DeviceWithSensorData,
  NewDevice,
  DeviceRegisteringInput,
  UpdatedDevice,
} from './schema';
import { DeviceRepository } from './repository';
import { v4 } from 'uuid';
import { User } from 'src/user/schema';
import { DataTypeRepository } from 'src/data_type/repository';
import { DataTypeWithDeviceSensorData } from 'src/data_type/schema';
import { DeviceSensorData } from './sensor_data/schema';

@Injectable()
export class DeviceService {
  @Inject(DeviceRepository) private readonly deviceRepository: DeviceRepository;
  @Inject(DataTypeRepository)
  private readonly dataTypeRepository: DataTypeRepository;

  public async processDraftToNewDeviceTransformation(
    deviceDraft: DeviceDraft,
    deviceRegisteringInput: DeviceRegisteringInput,
  ): Promise<NewDevice> {
    const transformedDraftToDevice: NewDevice = {
      uuid: v4(),
      name: deviceRegisteringInput.name,
      userUuid: deviceDraft.userUuid,
    };

    await this.deviceRepository.insertDevice(transformedDraftToDevice);

    return transformedDraftToDevice;
  }

  public async getUserDevice(user: User, deviceUuid: string): Promise<Device> {
    const userDevice: Device | undefined =
      await this.deviceRepository.findUserDeviceByUuid(user.uuid, deviceUuid);

    if (!userDevice)
      throw new NotFoundException("The device with this uuid doesn't exist");

    return userDevice;
  }

  public async getUserDeviceWithSensorData(
    user: User,
    deviceUuid: string,
    deviceSensorDataLimit?: number,
  ): Promise<DeviceWithSensorData> {
    const userDevice: Device = await this.getUserDevice(user, deviceUuid);

    const deviceDataTypesWithSensorData: Array<DataTypeWithDeviceSensorData> =
      await this.dataTypeRepository.findDataTypesWithDeviceSensorData(
        deviceUuid,
        deviceSensorDataLimit,
      );

    for (const deviceDataType of deviceDataTypesWithSensorData) {
      deviceDataType.deviceSensorData.sort(
        (
          deviceSensorData1: DeviceSensorData,
          deviceSensorData2: DeviceSensorData,
        ) =>
          deviceSensorData1.date.getTime() - deviceSensorData2.date.getTime(),
      );
    }

    const deviceWithSensorData: DeviceWithSensorData = {
      ...userDevice,
      data: deviceDataTypesWithSensorData,
    };

    return deviceWithSensorData;
  }

  public async updateUserDevice(
    user: User,
    deviceUuid: string,
    newDeviceContent: UpdatedDevice,
  ): Promise<Device> {
    const userDevice: Device = await this.getUserDevice(user, deviceUuid);

    const updatedUserDevice: Device = {
      ...userDevice,
      ...newDeviceContent,
    };

    this.deviceRepository.updateDevice(updatedUserDevice);

    return updatedUserDevice;
  }

  public async deleteUserDevice(user: User, deviceUuid: string): Promise<void> {
    const userDevice: Device = await this.getUserDevice(user, deviceUuid);

    await this.deviceRepository.deleteDevice(userDevice);
  }

  public async checkIfUserDeviceExist(
    userUuid: string,
    deviceUuid: string,
  ): Promise<void> {
    const isUserDeviceExist = await this.deviceRepository.isUserDeviceExist(
      userUuid,
      deviceUuid,
    );

    if (!isUserDeviceExist)
      throw new NotFoundException("The device with this uuid doesn't exist");
  }

  public async checkIfDeviceExist(deviceUuid: string): Promise<void> {
    const isDeviceExist = await this.deviceRepository.isDeviceExist(deviceUuid);

    if (!isDeviceExist)
      throw new NotFoundException("The device with this uuid doesn't exist");
  }
}
