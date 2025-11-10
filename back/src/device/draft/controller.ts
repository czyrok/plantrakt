import {
  Controller,
  Request,
  UseGuards,
  Inject,
  Post,
  Param,
} from '@nestjs/common';
import { AuthGuard } from '@nestjs/passport';
import { User } from 'src/user/schema';
import { DeviceDraftRepository } from './repository';
import { DeviceDraftService } from './service';
import { NewDeviceDraft, NewDeviceDraftResult } from './schema';
import { parseSchemaForResult } from 'src/root/tool/parse_schema_for_result';

@Controller('/devices')
export class DeviceDraftController {
  @Inject(DeviceDraftRepository)
  private readonly deviceDraftRepository: DeviceDraftRepository;

  @Inject(DeviceDraftService)
  private readonly deviceDraftService: DeviceDraftService;

  @UseGuards(AuthGuard('jwt'))
  @Post('/drafts')
  async postDeviceDraft(
    @Request() request: any,
  ): Promise<NewDeviceDraftResult> {
    const currentUser: User = request.user;

    const newDeviceDraft: NewDeviceDraft =
      await this.deviceDraftService.createUserDeviceDraft(currentUser);

    return parseSchemaForResult(NewDeviceDraftResult, newDeviceDraft);
  }

  @UseGuards(AuthGuard('jwt'))
  @Post('/:device_uuid/drafts')
  async postDeviceDraftForExistingDevice(
    @Request() request: any,
    @Param('device_uuid') deviceUuid: string,
  ): Promise<NewDeviceDraftResult> {
    const currentUser: User = request.user;

    const newDeviceDraft: NewDeviceDraft =
      await this.deviceDraftService.createUserDeviceDraft(
        currentUser,
        deviceUuid,
      );

    return parseSchemaForResult(NewDeviceDraftResult, newDeviceDraft);
  }
}
