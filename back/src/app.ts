import { NestFactory } from '@nestjs/core';
import { ConfigService } from '@nestjs/config';
import { WsAdapter } from '@nestjs/platform-ws';
import { RootModule } from './root/module';
import { ProcessEnvs } from './root/schema/process_envs';

async function bootstrap() {
  const app = await NestFactory.create(RootModule);

  const configService: ConfigService<ProcessEnvs> = app.get(ConfigService);

  app.useWebSocketAdapter(new WsAdapter(app));

  const appPort: number | undefined = configService.get('APP_PORT');

  if (!appPort) throw new Error("HTTP entrypoint's port is undefined");

  await app.listen(appPort, '0.0.0.0');
}

bootstrap();
