import { Module, forwardRef } from '@nestjs/common';
import { RootDatabaseModule } from 'src/root/database/module';
import { DeviceSensorDataRepository } from './repository';
import { DeviceSensorDataService } from './service';
import { DeviceModule } from '../module';

@Module({
  imports: [RootDatabaseModule, forwardRef(() => DeviceModule)],
  providers: [DeviceSensorDataRepository, DeviceSensorDataService],
  controllers: [],
  exports: [DeviceSensorDataService],
})
export class DeviceSensorDataModule {}
