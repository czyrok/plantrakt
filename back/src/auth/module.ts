import { Module, forwardRef } from '@nestjs/common';
import { PassportModule } from '@nestjs/passport';
import { JwtModule } from '@nestjs/jwt';
import { ConfigModule, ConfigService } from '@nestjs/config';
import { ProcessEnvs } from 'src/root/schema/process_envs';
import { UserModule } from 'src/user/module';
import { AuthService } from './service';
import { AuthJwtStrategy } from './jwt_strategy';

@Module({
  imports: [
    PassportModule,
    ConfigModule,
    JwtModule.registerAsync({
      imports: [ConfigModule],
      useFactory: async (configService: ConfigService<ProcessEnvs>) => ({
        secret: configService.get('AUTH_JWT_SECRET'),
        signOptions: {
          expiresIn: `${configService.get('AUTH_JWT_EXPIRATION_IN_MINUTES')}m`,
        },
      }),
      inject: [ConfigService],
    }),
    forwardRef(() => UserModule),
  ],
  providers: [AuthService, AuthJwtStrategy],
  controllers: [],
  exports: [AuthService],
})
export class AuthModule {}
