import { Inject, Injectable } from '@nestjs/common';
import { DeviceSensorDataRepository } from './repository';
import { NewDeviceSensorData, SaveDeviceSensorDataInput } from './schema';
import { DeviceService } from '../service';
import { DEFAULT_DATA_TYPES } from 'src/data_type/constants';

@Injectable()
export class DeviceSensorDataService {
  @Inject(DeviceSensorDataRepository)
  private readonly deviceSensorDataRepository: DeviceSensorDataRepository;
  @Inject(DeviceService)
  private readonly deviceService: DeviceService;

  public async saveDeviceSensorData(
    saveDeviceSensorDataInput: SaveDeviceSensorDataInput,
    deviceUuid: string,
  ): Promise<void> {
    await this.deviceService.checkIfDeviceExist(deviceUuid);

    const dateTypeUuid: string =
      DEFAULT_DATA_TYPES[saveDeviceSensorDataInput.dataType].uuid;

    const newDeviceSensorData: NewDeviceSensorData = {
      value: saveDeviceSensorDataInput.value,
      dataTypeUuid: dateTypeUuid,
      deviceUuid: deviceUuid,
    };

    await this.deviceSensorDataRepository.insertDeviceSensorData(
      newDeviceSensorData,
    );
  }
}
