import { Module, forwardRef } from '@nestjs/common';
import { DeviceIoService } from './service';
import { DeviceIoGateway } from './gateway';
import { JwtModule } from '@nestjs/jwt';
import { ConfigModule, ConfigService } from '@nestjs/config';
import { ProcessEnvs } from 'src/root/schema/process_envs';
import { DeviceSensorDataModule } from '../sensor_data/module';
import { DeviceDraftModule } from '../draft/module';
import { DeviceModule } from '../module';

@Module({
  imports: [
    JwtModule.registerAsync({
      imports: [ConfigModule],
      useFactory: async (configService: ConfigService<ProcessEnvs>) => ({
        secret: configService.get('DEVICE_JWT_SECRET'),
      }),
      inject: [ConfigService],
    }),
    DeviceDraftModule,
    DeviceSensorDataModule,
    forwardRef(() => DeviceModule),
  ],
  providers: [DeviceIoGateway, DeviceIoService],
  controllers: [],
  exports: [DeviceIoService],
})
export class DeviceIoModule {}
