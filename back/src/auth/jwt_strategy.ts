import { ExtractJwt, Strategy } from 'passport-jwt';
import { PassportStrategy } from '@nestjs/passport';
import { Injectable } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';
import { ProcessEnvs } from 'src/root/schema/process_envs';
import { User } from 'src/user/schema';

@Injectable()
export class AuthJwtStrategy extends PassportStrategy(Strategy) {
  public constructor(configService: ConfigService<ProcessEnvs>) {
    super({
      jwtFromRequest: ExtractJwt.fromAuthHeaderAsBearerToken(),
      secretOrKey: configService.get('AUTH_JWT_SECRET'),
      ignoreExpiration: false,
    });
  }

  validate(payload: any): User {
    return { uuid: payload.sub, username: payload.username };
  }
}
