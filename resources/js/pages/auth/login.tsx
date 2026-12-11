import { Form, Link } from '@inertiajs/react';
import AuthField from '@/components/auth-field';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import AccountLayout from '@/layouts/account-layout';

export default function Login() {
    return (
        <AccountLayout
            title="Iniciar sesión"
            footer={
                <Link className="account-link" href="/register">
                    Crear una cuenta
                </Link>
            }
        >
            <Form
                action="/login"
                method="post"
                transform={(data) => ({ ...data, remember: data.remember === 'true' })}
                resetOnError={['password']}
            >
                {({ errors, processing }) => (
                    <FieldGroup>
                        <AuthField
                            name="email"
                            label="Correo electrónico"
                            type="email"
                            autoComplete="username"
                            error={errors.email}
                        />
                        <AuthField
                            name="password"
                            label="Contraseña"
                            type="password"
                            autoComplete="current-password"
                            error={errors.password}
                        />
                        <div className="flex flex-wrap items-center justify-between gap-3">
                            <Field orientation="horizontal" className="w-auto">
                                <Checkbox id="remember" name="remember" value="true" />
                                <FieldLabel htmlFor="remember">Recordarme</FieldLabel>
                            </Field>
                            <Link className="account-link" href="/forgot-password">
                                ¿Olvidaste tu contraseña?
                            </Link>
                        </div>
                        <Button type="submit" disabled={processing}>
                            {processing ? 'Iniciando sesión…' : 'Iniciar sesión'}
                        </Button>
                    </FieldGroup>
                )}
            </Form>
        </AccountLayout>
    );
}
