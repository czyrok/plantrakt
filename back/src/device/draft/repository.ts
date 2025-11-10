import { Inject, Injectable } from '@nestjs/common';
import { DATABASE_CLIENT_CONNECTION_TAG } from 'src/root/database/constants';
import { DatabaseClientConnection } from 'src/root/database/type';
import { DeviceDraft, NewDeviceDraft } from './schema';
import { deviceDrafts } from 'src/root/database/schema';
import { eq } from 'drizzle-orm';

@Injectable()
export class DeviceDraftRepository {
  @Inject(DATABASE_CLIENT_CONNECTION_TAG)
  private readonly databaseClientConnection: DatabaseClientConnection;

  public async findDeviceDraftByCode(
    code: string,
  ): Promise<DeviceDraft | undefined> {
    const deviceDraft: DeviceDraft | undefined =
      await this.databaseClientConnection.client.query.deviceDrafts.findFirst({
        where: eq(deviceDrafts.code, code),
      });

    return deviceDraft;
  }

  public async insertDeviceDraft(
    newDeviceDraft: NewDeviceDraft,
  ): Promise<void> {
    await this.databaseClientConnection.client
      .insert(deviceDrafts)
      .values(newDeviceDraft);
  }
}
