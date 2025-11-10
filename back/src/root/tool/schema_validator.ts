import { BadRequestException, PipeTransform } from '@nestjs/common';
import { z } from 'zod';
import { fromZodError } from 'zod-validation-error';

export class RootToolSchemaValidator implements PipeTransform {
  public constructor(private zodSchema: z.ZodTypeAny) {}

  transform(value: unknown): any {
    const schemaParseResult = this.zodSchema.safeParse(value);

    if (!schemaParseResult.success) {
      const readableSchemaParseError = fromZodError(
        schemaParseResult.error,
      ).toString();

      throw new BadRequestException(readableSchemaParseError);
    }

    return schemaParseResult.data;
  }
}
