import { Form, Link } from '@inertiajs/react';
import AuthField from '@/components/auth-field';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import AccountLayout from '@/layouts/account-layout';

export default function Register() {
    return (
        <AccountLayout
            title="Crear una cuenta"
            footer={
                <Link className="account-link" href="/login">
                    Ya tengo una cuenta
                </Link>
            }
        >
            <Form action="/register" method="post">
                {({ errors, processing }) => (
                    <FieldGroup>
                        <AuthField name="name" label="Nombre" autoComplete="name" error={errors.name} />
                        <AuthField
                            name="email"
                            label="Correo electrónico"
                            type="email"
                            autoComplete="email"
                            error={errors.email}
                        />
                        <AuthField
                            name="password"
                            label="Contraseña"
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
                            {processing ? 'Creando cuenta…' : 'Crear cuenta'}
                        </Button>
                    </FieldGroup>
                )}
            </Form>
        </AccountLayout>
    );
}
