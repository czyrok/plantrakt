import { Controller, Post, Inject, Body, HttpCode } from '@nestjs/common';
import { UserLoginResult, UserCredentialsInput } from './schema';
import { RootToolSchemaValidator } from 'src/root/tool/schema_validator';
import { User } from 'src/user/schema';
import { AuthService } from 'src/auth/service';
import { parseSchemaForResult } from 'src/root/tool/parse_schema_for_result';

@Controller('/users')
export class UserController {
  @Inject(AuthService) private readonly authService: AuthService;

  @Post()
  async signUp(
    @Body(new RootToolSchemaValidator(UserCredentialsInput))
    body: UserCredentialsInput,
  ): Promise<void> {
    const username: string = body.username;
    const plainPassword: string = body.password;

    await this.authService.registerNewUser(username, plainPassword);
  }

  @Post('/credentials')
  @HttpCode(200)
  async login(
    @Body(new RootToolSchemaValidator(UserCredentialsInput))
    body: UserCredentialsInput,
  ): Promise<UserLoginResult> {
    const username: string = body.username;
    const plainPassword: string = body.password;

    const currentUser: User = await this.authService.loginUser(
      username,
      plainPassword,
    );

    const currentUserJwtToken = this.authService.getUserJwtToken(currentUser);

    return parseSchemaForResult(UserLoginResult, {
      token: currentUserJwtToken,
    });
  }
}
