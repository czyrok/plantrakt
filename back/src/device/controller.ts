import {
  Controller,
  Request,
  UseGuards,
  Inject,
  Get,
  Param,
  Patch,
  Body,
  Delete,
  Query,
  Post,
  HttpCode,
} from '@nestjs/common';
import { AuthGuard } from '@nestjs/passport';
import { User } from 'src/user/schema';
import { DeviceRepository } from './repository';
import {
  Device,
  DeviceWithSensorData,
  GetDeviceResult,
  GetDeviceWithSensorDataResult,
  GetDevicesResult,
  UpdatedDeviceInput,
} from './schema';
import { parseSchemaForResult } from 'src/root/tool/parse_schema_for_result';
import { DeviceService } from './service';
import { RootToolSchemaValidator } from 'src/root/tool/schema_validator';
import { DeviceSensorDataLimitInput } from './sensor_data/schema';
import { DeviceIoService } from './io/service';

@Controller('/devices')
export class DeviceController {
  @Inject(DeviceRepository) private readonly deviceRepository: DeviceRepository;
  @Inject(DeviceService) private readonly deviceService: DeviceService;
  @Inject(DeviceIoService)
  private readonly deviceIoService: DeviceIoService;

  @UseGuards(AuthGuard('jwt'))
  @Get()
  async getUserDevices(@Request() request: any): Promise<GetDevicesResult> {
    // TODOD manque la pagination
    const currentUser: User = request.user;

    const userDevices: Array<Device> =
      await this.deviceRepository.findDevicesByUserUuid(currentUser.uuid);

    return parseSchemaForResult(GetDevicesResult, {
      devices: userDevices,
    });
  }

  @UseGuards(AuthGuard('jwt'))
  @Get(':device_uuid')
  async getUserDevice(
    @Request() request: any,
    @Param('device_uuid') deviceUuid: string,
    @Query(
      'device_sensor_data_limit',
      new RootToolSchemaValidator(DeviceSensorDataLimitInput),
    )
    deviceSensorDataLimit: number,
  ): Promise<GetDeviceWithSensorDataResult> {
    const currentUser: User = request.user;

    const userDeviceWithSensorData: DeviceWithSensorData =
      await this.deviceService.getUserDeviceWithSensorData(
        currentUser,
        deviceUuid,
        deviceSensorDataLimit,
      );

    return parseSchemaForResult(
      GetDeviceWithSensorDataResult,
      userDeviceWithSensorData,
    );
  }

  @UseGuards(AuthGuard('jwt'))
  @Patch(':device_uuid')
  async patchUserDevice(
    @Request() request: any,
    @Param('device_uuid') deviceUuid: string,
    @Body(new RootToolSchemaValidator(UpdatedDeviceInput))
    newDeviceContent: UpdatedDeviceInput,
  ): Promise<GetDeviceResult> {
    const currentUser: User = request.user;

    const userDevice: Device = await this.deviceService.updateUserDevice(
      currentUser,
      deviceUuid,
      newDeviceContent,
    );

    return parseSchemaForResult(GetDeviceResult, userDevice);
  }

  @UseGuards(AuthGuard('jwt'))
  @Delete(':device_uuid')
  async deleteUserDevice(
    @Request() request: any,
    @Param('device_uuid') deviceUuid: string,
  ): Promise<void> {
    const currentUser: User = request.user;

    await this.deviceService.deleteUserDevice(currentUser, deviceUuid);
  }

  @UseGuards(AuthGuard('jwt'))
  @Post(':device_uuid/leds')
  @HttpCode(204)
  async triggerDeviceLedFlash(
    @Request() request: any,
    @Param('device_uuid') deviceUuid: string,
  ): Promise<void> {
    const currentUser: User = request.user;

    await this.deviceIoService.triggerDeviceLedFlash(currentUser, deviceUuid);
  }

  @UseGuards(AuthGuard('jwt'))
  @Post(':device_uuid/plants')
  @HttpCode(204)
  async triggerDeviceWater(
    @Request() request: any,
    @Param('device_uuid') deviceUuid: string,
  ): Promise<void> {
    const currentUser: User = request.user;

    await this.deviceIoService.triggerDeviceWater(currentUser, deviceUuid);
  }
}
