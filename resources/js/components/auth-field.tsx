import type { ComponentProps } from 'react';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';

type Props = ComponentProps<typeof Input> & {
    name: string;
    label: string;
    error?: string;
};

export default function AuthField({ name, label, error, ...props }: Props) {
    const errorId = error ? `${name}-error` : undefined;

    return (
        <Field data-invalid={Boolean(error)}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <Input required {...props} id={name} name={name} aria-invalid={Boolean(error)} aria-describedby={errorId} />
            {error && <FieldError id={errorId}>{error}</FieldError>}
        </Field>
    );
}
