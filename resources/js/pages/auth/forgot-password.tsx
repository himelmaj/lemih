import { Form, Link } from '@inertiajs/react';
import AuthField from '@/components/auth-field';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import AccountLayout from '@/layouts/account-layout';

export default function ForgotPassword() {
    return (
        <AccountLayout
            title="Recuperar contraseña"
            footer={
                <Link className="account-link" href="/login">
                    Volver a iniciar sesión
                </Link>
            }
        >
            <Form action="/forgot-password" method="post">
                {({ errors, processing }) => (
                    <FieldGroup>
                        <AuthField
                            name="email"
                            label="Correo electrónico"
                            type="email"
                            autoComplete="email"
                            error={errors.email}
                        />
                        <Button type="submit" disabled={processing}>
                            {processing ? 'Enviando…' : 'Enviar enlace de recuperación'}
                        </Button>
                    </FieldGroup>
                )}
            </Form>
        </AccountLayout>
    );
}
