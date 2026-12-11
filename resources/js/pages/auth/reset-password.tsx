import { Form, Link } from '@inertiajs/react';
import AuthField from '@/components/auth-field';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import AccountLayout from '@/layouts/account-layout';

type Props = { email: string; token: string };

export default function ResetPassword({ email, token }: Props) {
    return (
        <AccountLayout
            title="Restablecer contraseña"
            footer={
                <Link className="account-link" href="/forgot-password">
                    Solicitar otro enlace
                </Link>
            }
        >
            <Form action="/reset-password" method="post">
                {({ errors, processing }) => (
                    <FieldGroup>
                        <input type="hidden" name="token" value={token} />
                        <AuthField
                            name="email"
                            label="Correo electrónico"
                            type="email"
                            autoComplete="username"
                            readOnly={Boolean(email)}
                            defaultValue={email}
                            error={errors.email ?? errors.token}
                        />
                        <AuthField
                            name="password"
                            label="Nueva contraseña"
                            type="password"
                            autoComplete="new-password"
                            error={errors.password}
                        />
                        <AuthField
                            name="password_confirmation"
                            label="Confirmar contraseña"
                            type="password"
                            autoComplete="new-password"
                            error={errors.password_confirmation}
                        />
                        <Button type="submit" disabled={processing}>
                            {processing ? 'Guardando…' : 'Guardar contraseña'}
                        </Button>
                    </FieldGroup>
                )}
            </Form>
        </AccountLayout>
    );
}
