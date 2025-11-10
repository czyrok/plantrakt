import { Inject, Injectable } from '@nestjs/common';
import { eq } from 'drizzle-orm';
import { NewUser, User } from './schema';
import { DATABASE_CLIENT_CONNECTION_TAG } from 'src/root/database/constants';
import { DatabaseClientConnection } from 'src/root/database/type';
import { users } from 'src/root/database/schema';

@Injectable()
export class UserRepository {
  @Inject(DATABASE_CLIENT_CONNECTION_TAG)
  private readonly databaseClientConnection: DatabaseClientConnection;

  public async findUserByUsername(username: string): Promise<User | undefined> {
    const user: User | undefined =
      await this.databaseClientConnection.client.query.users.findFirst({
        where: eq(users.username, username),
      });

    return user;
  }

  public async findUserByUuid(uuid: string): Promise<User | undefined> {
    const user: User | undefined =
      await this.databaseClientConnection.client.query.users.findFirst({
        where: eq(users.uuid, uuid),
      });

    return user;
  }

  public async insertUser(newUser: NewUser): Promise<void> {
    await this.databaseClientConnection.client.insert(users).values(newUser);
  }
}
