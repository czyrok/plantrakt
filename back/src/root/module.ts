import { Module } from '@nestjs/common';
import { ConfigModule } from '@nestjs/config';
import { fromZodError } from 'zod-validation-error';
import { ProcessEnvs } from './schema/process_envs';
import { UserModule } from 'src/user/module';
import { RootToolLoggerService } from './tool/logger_service';
import { DeviceModule } from 'src/device/module';
import { AuthModule } from 'src/auth/module';
import { DataTypeModule } from 'src/data_type/module';

@Module({
  imports: [
    ConfigModule.forRoot({
      envFilePath: [
        '.env',
        '.env.local',
        '.env.production',
        '.env.production.local',
      ],
      load: [
        () => {
          const envParseResult = ProcessEnvs.safeParse(process.env);

          if (envParseResult.success === false) {
            const readableZodError = fromZodError(
              envParseResult.error,
            ).toString();

            throw new Error(readableZodError);
          }

          return envParseResult.data;
        },
      ],
      expandVariables: true,
    }),
    AuthModule,
    UserModule,
    DeviceModule,
    DataTypeModule,
  ],
  providers: [RootToolLoggerService],
  controllers: [],
})
export class RootModule {}
