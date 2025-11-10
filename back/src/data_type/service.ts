import { Inject, Injectable } from '@nestjs/common';
import { DataTypeRepository } from './repository';
import { DEFAULT_DATA_TYPES } from './constants';
import { DataType } from './schema';

@Injectable()
export class DataTypeService {
  @Inject(DataTypeRepository)
  private readonly dataTypeRepository: DataTypeRepository;

  public async getDefaultDataTypeUuidsAlreadyInDatabase(): Promise<
    Array<string>
  > {
    const defaultDataTypeUuids: Array<string> = Object.values(
      DEFAULT_DATA_TYPES,
    ).map((dataType) => dataType.uuid);

    const defaultDataTypesAlreadyInDatabase: Array<DataType> =
      await this.dataTypeRepository.findDataTypesByUuids(defaultDataTypeUuids);

    const defaultDataTypeUuidsAlreadyInDatabase: Array<string> =
      defaultDataTypesAlreadyInDatabase.map((dataType) => dataType.uuid);

    return defaultDataTypeUuidsAlreadyInDatabase;
  }

  public async seedDatabaseWithDefaultDataTypes(
    alreadyDefinedDataTypeUuid: Array<string>,
  ): Promise<void> {
    const defaultDataTypes = Object.values(DEFAULT_DATA_TYPES);

    const defaultDataTypesNeedToBeAdded = defaultDataTypes.filter(
      (dataType) => !alreadyDefinedDataTypeUuid.includes(dataType.uuid),
    );

    const dataTypeInsertPromises: Array<Promise<void>> =
      defaultDataTypesNeedToBeAdded.map((dataType) => {
        return this.dataTypeRepository.insertDataType(dataType);
      });

    await Promise.all(dataTypeInsertPromises);
  }
}
