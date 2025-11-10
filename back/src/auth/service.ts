import {
  BadRequestException,
  Inject,
  Injectable,
  UnauthorizedException,
} from '@nestjs/common';
import { compare, hash } from 'bcrypt';
import { JwtService } from '@nestjs/jwt';
import { UserRepository } from 'src/user/repository';
import { NewUser, User } from 'src/user/schema';

@Injectable()
export class AuthService {
  @Inject(UserRepository) private readonly userRepository: UserRepository;
  @Inject(JwtService) private readonly jwtService: JwtService;

  public async isUserCredentialsValid(
    user: User,
    plainPassword: string,
  ): Promise<boolean> {
    if (!user?.password) return false;

    const hashPasswordComparaisonResult = await compare(
      plainPassword,
      user.password,
    );

    if (!hashPasswordComparaisonResult) return false;

    return true;
  }

  public getUserJwtToken(user: User): string {
    return this.jwtService.sign({
      sub: user.uuid,
      username: user.username,
    });
  }

  public async loginUser(
    username: string,
    plainPassword: string,
  ): Promise<User> {
    const user: User | undefined =
      await this.userRepository.findUserByUsername(username);

    if (!user)
      throw new BadRequestException('This username does not exist as a user');

    const isUserCredentialsValid = await this.isUserCredentialsValid(
      user,
      plainPassword,
    );

    if (!isUserCredentialsValid)
      throw new UnauthorizedException('Invalid password');

    return user;
  }

  public async registerNewUser(
    username: string,
    plainPassword: string,
  ): Promise<NewUser> {
    const existingUserWithSameUsername: User | undefined =
      await this.userRepository.findUserByUsername(username);

    if (existingUserWithSameUsername)
      throw new BadRequestException('A user with this username already exists');

    const hashedPassword = await hash(plainPassword, 10);

    const newUser: NewUser = {
      username,
      password: hashedPassword,
    };

    await this.userRepository.insertUser(newUser);

    return newUser;
  }
}
