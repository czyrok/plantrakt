import { Module } from '@nestjs/common';
import { UserRepository } from './repository';
import { RootDatabaseModule } from 'src/root/database/module';
import { UserController } from './controller';
import { AuthModule } from 'src/auth/module';

@Module({
  imports: [RootDatabaseModule, AuthModule],
  providers: [UserRepository],
  controllers: [UserController],
  exports: [UserRepository],
})
export class UserModule {}
