import { Inject, Injectable, NotFoundException } from '@nestjs/common';
import { RootToolSchemaValidator } from 'src/root/tool/schema_validator';
import { WebSocket, WebSocketServer } from 'ws';
import { z } from 'zod';
import {
  DevicePartial,
  DeviceRegisteringResult,
  NewDevice,
  DeviceRegisteringInput,
} from '../schema';
import { JwtService } from '@nestjs/jwt';
import { DeviceDraft } from '../draft/schema';
import { DeviceDraftService } from '../draft/service';
import { DeviceService } from '../service';
import { SaveDeviceSensorDataInput } from '../sensor_data/schema';
import { DeviceSensorDataService } from '../sensor_data/service';
import { User } from 'src/user/schema';

@Injectable()
export class DeviceIoService {
  @Inject(JwtService) private readonly jwtService: JwtService;
  @Inject(DeviceDraftService)
  private readonly deviceDraftService: DeviceDraftService;
  @Inject(DeviceService)
  private readonly deviceService: DeviceService;
  @Inject(DeviceSensorDataService)
  private readonly deviceSensorDataService: DeviceSensorDataService;

  private _webSocketServer: WebSocketServer | undefined = undefined;

  public set webSocketServer(value: WebSocketServer) {
    this._webSocketServer = value;
  }

  public get webSocketServerClients(): Set<WebSocket> | undefined {
    return this._webSocketServer?.clients;
  }

  public getDeviceClient(deviceUuid: string): WebSocket | undefined {
    if (!this.webSocketServerClients) return;

    for (const client of this.webSocketServerClients) {
      // TODOD faire un .d.ts
      const clientDeviceUuid = (client as any).deviceUuid;

      if (clientDeviceUuid !== deviceUuid) continue;
      //if (client.readyState !== WebSocket.OPEN) continue;

      return client;
    }
  }

  public async processDeviceRegistering(
    client: WebSocket,
    deviceRegisteringInput: DeviceRegisteringInput,
  ): Promise<void> {
    const deviceDraft: DeviceDraft =
      await this.deviceDraftService.getDeviceDraftByCode(
        deviceRegisteringInput.code,
      );

    // TODOD supprimer le draft

    let deviceUuid: string;

    if (deviceDraft.deviceUuid) {
      deviceUuid = deviceDraft.deviceUuid;
    } else {
      const newDevice: NewDevice =
        await this.deviceService.processDraftToNewDeviceTransformation(
          deviceDraft,
          deviceRegisteringInput,
        );

      deviceUuid = newDevice.uuid;
    }

    const deviceJwtToken: string = this.getDeviceJwtToken(deviceUuid);

    // TODOD faire un .d.ts
    (client as any).deviceUuid = deviceUuid;

    this.sendRegisteringConfirmationEvent(client, {
      token: deviceJwtToken,
    });
  }

  public async processNewDeviceSensorData(
    saveDeviceSensorDataInput: SaveDeviceSensorDataInput,
  ): Promise<void> {
    const deviceJwtToken: string = saveDeviceSensorDataInput.token;

    const device: DevicePartial = this.getDeviceFromJwtToken(deviceJwtToken);

    await this.deviceSensorDataService.saveDeviceSensorData(
      saveDeviceSensorDataInput,
      device.uuid,
    );
  }

  public sendRegisteringConfirmationEvent(
    client: WebSocket,
    deviceRegisteringResult: DeviceRegisteringResult,
  ): void {
    this.sendMessageUsingClient(client, 'register', deviceRegisteringResult);
  }

  public sendFlashLedEvent(deviceUuid: string): void {
    this.sendMessageUsingUuid(deviceUuid, 'flash-led');
  }

  public sendWaterEvent(deviceUuid: string): void {
    this.sendMessageUsingUuid(deviceUuid, 'water');
  }

  public sendMessageUsingUuid(
    deviceUuid: string,
    event: string,
    data?: any,
  ): void {
    const deviceClient: WebSocket | undefined =
      this.getDeviceClient(deviceUuid);

    if (!deviceClient)
      throw new NotFoundException('The device seems to be offline');

    this.sendMessageUsingClient(deviceClient, event, data);
  }

  public sendMessageUsingClient(
    client: WebSocket,
    event: string,
    data?: any,
  ): void {
    if (!data)
      return client.send(
        JSON.stringify({
          event: event,
        }),
      );

    client.send(
      JSON.stringify({
        event: event,
        data: data,
      }),
    );
  }

  public parseMessageData(zodSchema: z.ZodTypeAny, data: any): any {
    const schemaValidator = new RootToolSchemaValidator(zodSchema);

    const parsedData = schemaValidator.transform(data);

    return parsedData;
  }

  public getDeviceJwtToken(deviceUuid: string): string {
    return this.jwtService.sign({
      sub: deviceUuid,
    });
  }

  public getDeviceFromJwtToken(jwtToken: string): DevicePartial {
    const decodedJwtToken = this.jwtService.decode(jwtToken);

    return {
      uuid: decodedJwtToken.sub,
    };
  }

  public async triggerDeviceLedFlash(
    user: User,
    deviceUuid: string,
  ): Promise<void> {
    await this.deviceService.checkIfUserDeviceExist(user.uuid, deviceUuid);

    this.sendFlashLedEvent(deviceUuid);
  }

  public async triggerDeviceWater(
    user: User,
    deviceUuid: string,
  ): Promise<void> {
    await this.deviceService.checkIfUserDeviceExist(user.uuid, deviceUuid);

    try {
      this.sendWaterEvent(deviceUuid);

      await this.deviceService.updateUserDevice(user, deviceUuid, {
        lastTriggering: new Date(),
      });
    } catch (error) {
      throw error;
    }
  }
}
