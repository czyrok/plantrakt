import { Module, forwardRef } from '@nestjs/common';
import { RootDatabaseModule } from 'src/root/database/module';
import { DeviceDraftRepository } from './repository';
import { DeviceDraftController } from './controller';
import { DeviceDraftService } from './service';
import { DeviceModule } from '../module';

@Module({
  imports: [RootDatabaseModule, forwardRef(() => DeviceModule)],
  providers: [DeviceDraftRepository, DeviceDraftService],
  controllers: [DeviceDraftController],
  exports: [DeviceDraftService],
})
export class DeviceDraftModule {}
