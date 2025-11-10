import { BadRequestException, Inject, Injectable } from '@nestjs/common';
import { DeviceDraft, NewDeviceDraft } from './schema';
import { User } from 'src/user/schema';
import { DeviceDraftRepository } from './repository';
import { DeviceService } from '../service';

@Injectable()
export class DeviceDraftService {
  @Inject(DeviceDraftRepository)
  private readonly deviceDraftRepository: DeviceDraftRepository;

  @Inject(DeviceService)
  private readonly deviceService: DeviceService;

  public async getDeviceDraftByCode(code: string): Promise<DeviceDraft> {
    const deviceDraft: DeviceDraft | undefined =
      await this.deviceDraftRepository.findDeviceDraftByCode(code);

    if (!deviceDraft)
      throw new BadRequestException(
        "The device draft with this code doesn't exist",
      );

    return deviceDraft;
  }

  public generateDeviceDraftCode(): string {
    const randomNumber = Math.random();

    const randomFirstSixNumbers = Math.trunc(randomNumber * 1000000);

    return '' + randomFirstSixNumbers;
  }

  public async generateNewUserDeviceDraft(
    userUuid: string,
    existingDeviceUuid?: string,
  ): Promise<NewDeviceDraft> {
    const generatedDeviceDraftCode = this.generateDeviceDraftCode();

    const newDeviceDraft: NewDeviceDraft = {
      code: generatedDeviceDraftCode,
      userUuid,
      deviceUuid: existingDeviceUuid,
    };

    return newDeviceDraft;
  }

  public async createUserDeviceDraft(
    user: User,
    existingDeviceUuid?: string,
  ): Promise<NewDeviceDraft> {
    if (existingDeviceUuid)
      await this.deviceService.checkIfUserDeviceExist(
        user.uuid,
        existingDeviceUuid,
      );

    const newDeviceDraft: NewDeviceDraft =
      await this.generateNewUserDeviceDraft(user.uuid, existingDeviceUuid);

    await this.deviceDraftRepository.insertDeviceDraft(newDeviceDraft);

    return newDeviceDraft;
  }
}
