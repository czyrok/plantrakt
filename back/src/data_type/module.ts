import { Module } from '@nestjs/common';
import { RootDatabaseModule } from 'src/root/database/module';
import { DataTypeRepository } from './repository';
import { DataTypeService } from './service';

@Module({
  imports: [RootDatabaseModule],
  providers: [DataTypeRepository, DataTypeService],
  controllers: [],
  exports: [DataTypeRepository],
})
export class DataTypeModule {}
