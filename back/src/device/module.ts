import { Module } from '@nestjs/common';
import { DeviceRepository } from './repository';
import { DeviceController } from './controller';
import { RootDatabaseModule } from 'src/root/database/module';
import { DeviceDraftModule } from './draft/module';
import { DeviceService } from './service';
import { DataTypeModule } from 'src/data_type/module';
import { DeviceIoModule } from './io/module';

@Module({
  imports: [
    RootDatabaseModule,
    DeviceDraftModule,
    DeviceIoModule,
    DataTypeModule,
  ],
  providers: [DeviceRepository, DeviceService],
  controllers: [DeviceController],
  exports: [DeviceService],
})
export class DeviceModule {}
