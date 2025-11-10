import {
  SubscribeMessage,
  WebSocketGateway,
  OnGatewayInit,
} from '@nestjs/websockets';
import { WebSocket, WebSocketServer } from 'ws';
import { DeviceIoService } from './service';
import { Inject } from '@nestjs/common';
import { DeviceRegisteringInput } from '../schema';
import { SaveDeviceSensorDataInput } from '../sensor_data/schema';

@WebSocketGateway({
  cors: {
    origin: '*',
    keepAlive: false,
  },
})
export class DeviceIoGateway implements OnGatewayInit {
  @Inject(DeviceIoService) private readonly deviceIoService: DeviceIoService;

  afterInit(server: WebSocketServer): void {
    this.deviceIoService.webSocketServer = server;
  }

  @SubscribeMessage('register')
  public async register(client: WebSocket, messageData: any): Promise<void> {
    try {
      const parsedMessageData: DeviceRegisteringInput =
        this.deviceIoService.parseMessageData(
          DeviceRegisteringInput,
          messageData,
        );

      await this.deviceIoService.processDeviceRegistering(
        client,
        parsedMessageData,
      );
    } catch (error) {
      client.close();

      throw error;
    }
  }

  @SubscribeMessage('sensor-data')
  public async saveDeviceSensorData(
    client: WebSocket,
    messageData: any,
  ): Promise<void> {
    try {
      const parsedMessageData: SaveDeviceSensorDataInput =
        this.deviceIoService.parseMessageData(
          SaveDeviceSensorDataInput,
          messageData,
        );

      await this.deviceIoService.processNewDeviceSensorData(parsedMessageData);
    } catch (error) {
      client.close();

      throw error;
    }
  }
}
